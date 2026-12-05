//! The leases a worker's session holds, as it says them to the node on
//! the connection that holds its presence. Its account may not write
//! the mesh's folders, so the node writes the holding other sessions
//! read and every link carries, as this machine's own, and lets it go
//! with the presence.

use serde_json::Value;

use super::{Holdings, Present, Reply, Said};
use crate::store::Store;

/// The most leases a session may say it holds: a change lease a file
/// it edits, so far more than any holds at once.
const MOST_LEASES: usize = 256;

/// The longest one lease may be, as JSON, in bytes: its subject is a
/// path, and a holding is read by every session of the machine.
const LONGEST_LEASE: usize = 4096;

/// Refuses `leases` past what a session may say it holds, whole, since
/// a list kept in part would say the session holds what it doesn't.
fn bounded(leases: &[Value]) -> Result<(), String> {
    if leases.len() > MOST_LEASES {
        return Err(format!(
            "a session holds at most {MOST_LEASES} leases, and this says {}",
            leases.len()
        ));
    }
    for (at, lease) in leases.iter().enumerate() {
        if !lease.is_object() {
            return Err(format!("a lease is an object, and the one at {at} isn't"));
        }
        let long = lease.to_string().len();
        if long > LONGEST_LEASE {
            return Err(format!(
                "a lease is at most {LONGEST_LEASE} bytes, and the one at {at} is {long}"
            ));
        }
    }
    Ok(())
}

impl Holdings {
    /// Marks whether the node wrote the holding of the session
    /// connection `id` holds, and says whether it had.
    fn leased(&self, id: u64, wrote: bool) -> bool {
        let mut held = self.lock();
        let Some(connection) = held.connections.get_mut(&id) else {
            return false;
        };
        std::mem::replace(&mut connection.leased, wrote)
    }
}

impl<S: Store> Present<'_, S> {
    /// Keeps `leases` as the whole of what the session this connection
    /// holds has leased, or lets its holding go where there are none.
    /// The node writes it as the session's own on this machine
    /// ([`Store::put_own_leases`]); what the session says of whose it is
    /// counts for nothing, since the connection says whose.
    pub(super) fn lease(&self, leases: &[Value]) -> Reply {
        let holding = self
            .holdings
            .of(self.id)
            .ok_or_else(|| "no presence is held on this connection".to_owned())?;
        bounded(leases)?;
        let session = &holding.session;
        (self.shared.store)
            .put_own_leases(session, leases)
            .map_err(|error| format!("the leases of {session} aren't kept: {error}"))?;
        self.holdings.leased(self.id, true);
        Ok(Said::Leased)
    }

    /// Lets go the holding of `session`, which this connection held,
    /// as its presence is let go, where the node wrote it: a
    /// connection that said no leases leaves a holding as it stands,
    /// since a harness from before the ask writes its own.
    pub(super) fn unlease(&self, session: &str) {
        if self.holdings.leased(self.id, false)
            && let Err(error) = self.shared.store.put_own_leases(session, &[])
        {
            said!("a worker's leases of {session} couldn't be let go: {error}");
        }
    }
}
