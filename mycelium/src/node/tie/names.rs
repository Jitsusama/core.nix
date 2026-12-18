//! The names every cell goes by as the node's ties name it, kept
//! until one moves.
//!
//! The names are asked for at every ask of the ties, of the hubs, of
//! a weaving and of what the machine says of its talk, and a weaving
//! asks them only to know whether it still stands. Made at each ask
//! they are made of every session the node holds, though a name moves
//! only when a session comes, goes or changes a word that bears one
//! ([`crate::state::State::named`]), or when one arrives as a cell or
//! is carried in again, which the arrivals count. So the node keeps
//! the names with what it had counted when it made them, and makes
//! them anew only once a count has moved.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, PoisonError};

use super::folded::Day;
use super::{fold_listed, lay_own};
use crate::node::{Shared, hub, woven};
use crate::record::Session;
use crate::store::Store;

/// What a node had counted when it made its names: how many times a
/// name moved among its sessions, how many carries it noted and how
/// many readings changed the cell a session goes by.
type Counted = [u64; 3];

/// The names a node last made, and what it had counted then.
#[derive(Default)]
pub struct Names(Mutex<Option<(Counted, Arc<woven::Who>)>>);

impl<S: Store> Shared<S> {
    /// Each name a cell goes by, by that name, as its ties name it
    /// ([`Self::names_made`]): the names kept, where nothing counted
    /// has moved since they were made, and else made anew and kept.
    /// The arrivals are counted before the sessions are taken and the
    /// cells that stand are read, and each counts a change once it
    /// holds it, so names kept at a count hold at least what was
    /// counted, and any change since has moved the count.
    pub(in crate::node) fn who(&self) -> Arc<woven::Who> {
        let [noted, arrived] = Day::told(self);
        let inner = self.lock();
        let counted = [inner.state.named(), noted, arrived];
        let mut kept = self.names.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((_, names)) = kept.as_ref().filter(|(at, _)| *at == counted) {
            return Arc::clone(names);
        }
        let names = Arc::new(self.names_made(inner.state.each_session()));
        *kept = Some((counted, Arc::clone(&names)));
        names
    }

    /// Each name a cell goes by, by that name, made of `sessions`,
    /// every one the node holds: each session's addresses its own,
    /// and a session that arrived as the cell it brought. The fold
    /// follows the hubs ([`hub::one_each`]):
    /// this machine's own addresses come first, then the names its
    /// holders list, then the own addresses of holders elsewhere,
    /// then the names this machine's other sessions list, then the
    /// own addresses of the other sessions elsewhere, then the names
    /// sessions elsewhere list. So no session elsewhere takes a name
    /// a holder here goes by or lists; none here that holds no
    /// subject takes the own address of a holder elsewhere, which
    /// stands among a subject's fits all the same and would read as
    /// never heard; and none elsewhere that holds no subject takes a
    /// name a session here lists, where the hubs place neither. A session
    /// that arrived is not named the cell it brought where another holder
    /// here goes by the address it runs under, whatever it holds itself,
    /// nor, holding no subject, where a holder elsewhere does: that holder
    /// is the fit, counted by the address, and a subject is free to say.
    /// The cell names itself all the same, so none that lists its name
    /// takes it.
    fn names_made<'s>(&self, sessions: impl Iterator<Item = &'s Session>) -> woven::Who {
        type Two<'a> = (Vec<&'a Session>, Vec<&'a Session>);
        let here = |session: &&Session| session.machine == self.machine;
        let holds = |session: &&Session| hub::holds(session);
        let (own, far): Two = sessions.partition(here);
        let (holders, others): Two = own.iter().copied().partition(holds);
        let (far_holders, far_others): Two = far.iter().copied().partition(holds);
        let mut aliases = woven::Who::new();
        lay_own(&mut aliases, own.iter().copied());
        fold_listed(&mut aliases, holders.iter().copied());
        lay_own(&mut aliases, far_holders.iter().copied());
        fold_listed(&mut aliases, others);
        lay_own(&mut aliases, far_others);
        fold_listed(&mut aliases, far);
        let mut held_here: HashMap<String, usize> = HashMap::new();
        for holder in &holders {
            *held_here
                .entry(holder.address.to_ascii_uppercase())
                .or_default() += 1;
        }
        let held_far: HashSet<String> = far_holders
            .iter()
            .map(|session| session.address.to_ascii_uppercase())
            .collect();
        let (stand, withheld): Two = own.into_iter().partition(|session| {
            let address = session.address.to_ascii_uppercase();
            let here = held_here.get(&address).copied().unwrap_or_default();
            if hub::holds(session) {
                here < 2
            } else {
                here == 0 && !held_far.contains(&address)
            }
        });
        self.arrivals.alias(stand, &mut aliases);
        self.arrivals.pin(withheld, &mut aliases);
        aliases
    }
}
