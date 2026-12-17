//! The other machines of the realm as this node lists them, every one
//! or those named.
//!
//! Nearly everything the node judges reads every other machine: where
//! work goes, what stops and starts, what its lists say. One reader
//! does not. The node is told of a machine each time that machine's
//! record moves, which with forty machines is many times a minute, and
//! it then says that one machine's line to its tray
//! (`sensed/kept_said.rs`). It had every machine listed for that line
//! and kept the one: the store stamped each row it keeps, and the
//! marks of each one's link were read beside it, for a line of one.
//! A cloud node with no session at work spent about a twelfth of its
//! processor so, by one profile of it.
//!
//! So a reader of the few asks for them by name
//! ([`Shared::others_named`]), and the store is asked of those alone
//! ([`crate::store::Staying`]). Each is listed by the one judgement
//! every machine is, but for the cordons other nodes say: those are
//! worked out over every machine's record and kept in mind from one
//! ask to the next (`demand/heard.rs`), so an ask of a few would
//! forget the rest. They only mark a machine that declares something
//! of itself, and move nothing of how one stands, which is all a
//! reader by name is to read.

use std::collections::BTreeSet;

use super::{Shared, demand};
use crate::store::{Staying, Store};
use crate::{facts, made};

impl<S: Store> Shared<S> {
    /// Each other machine of the realm that hasn't left, as its links last
    /// carried it, held for agents where this node lends it to them
    /// ([`made::Book::agent_machines`]), reaching and refusing as its maker
    /// marked it ([`demand::Demand::mark`]), and tainted as its taints
    /// file and the cordons it hears say (`demand/heard.rs`). One stopped
    /// reads so only where [`Shared::stop_stands`], else out of reach, so
    /// placement and a start waiting for a redial judge a stop as health
    /// does. One no way in names any more ([`super::given::Unnamed`]) is
    /// left out, so it reads out of reach on no run after its way went,
    /// unless the book holds a make of it, may have lost one, or lends
    /// it to agents.
    pub(super) fn others(&self) -> Vec<facts::Machine> {
        let (staying, tainted) = self.tainted(self.staying(None));
        self.listed(staying, &tainted)
    }

    /// Those of `named` among [`Self::others`], the store asked of them
    /// alone, for a reader of how each stands: listed as every other
    /// is, but with no cordon another node says.
    pub(super) fn others_named(&self, named: &BTreeSet<String>) -> Vec<facts::Machine> {
        self.listed(self.staying(Some(named)), &self.demand.tainted())
    }

    /// The other machines the store holds that stay, those `named` or
    /// every one. Its own and those that left are the store's to leave
    /// out, which copies no row it doesn't answer.
    fn staying(&self, named: Option<&BTreeSet<String>>) -> Vec<facts::Machine> {
        let (but, now) = (self.machine.as_str(), jiff::Timestamp::now());
        self.store.machines_staying(&Staying { named, but, now })
    }

    /// Those of `staying` this node lists, each as it says it, with
    /// what `tainted` gives each.
    fn listed(
        &self,
        staying: Vec<facts::Machine>,
        tainted: &demand::Tainted,
    ) -> Vec<facts::Machine> {
        let shared = self.book.agent_machines();
        let made::Ends { until, doubt } = self.book.ends();
        let booked =
            |name: &String| shared.contains(name) || until.contains_key(name) || doubt.of(name);
        let mut unnamed = self.run.unnamed(&self.store);
        (staying.into_iter())
            .filter(|one| booked(&one.name) || !unnamed.leaves_out(&one.name))
            .map(|mut one| {
                // Held as the node names it, set both ways, so a carry
                // takes a machine lent for agents as placement does and
                // nothing a machine says of itself counts.
                one.held_for = if shared.contains(&one.name) {
                    facts::HeldFor::Agents
                } else {
                    facts::HeldFor::AsBooked
                };
                // How much its cells talked orders this node's hubs
                // ([`Self::talk_said`]) and is served to nobody.
                one.talked = None;
                self.unless_stop_stands(&mut one);
                self.demand.mark(&mut one, &doubt);
                // After its marks, so a `world` taint the file gives never
                // joins those the marks keep till the machine is let go:
                // the file's taints last only while it names them.
                demand::taint(&mut one, tainted);
                one
            })
            .collect()
    }
}
