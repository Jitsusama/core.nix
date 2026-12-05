//! The leases a worker's session holds, as it says them to the node on
//! the connection that holds its presence. Its account may not write
//! the mesh's folders, so the node writes the holding other sessions
//! read and every link carries, as this machine's own, and lets it go
//! with the presence.

use std::time::{Duration, Instant};

use serde_json::Value;

use super::{Holdings, Present, Reply, Said};
use crate::store::Store;

/// The most leases a session may say it holds: a change lease a file
/// it edits, so far more than any holds at once.
const MOST_LEASES: usize = 256;

/// The longest one lease may be, as the node writes it, in bytes: its
/// subject is a path, and a holding is read by every session of the
/// machine.
const LONGEST_LEASE: usize = 4096;

/// The most a session's leases may come to in all, as the node writes
/// them, in bytes: a holding that moved is sent whole over every link
/// at once, so this is what one ask may cost each of them.
const MOST_BYTES: usize = 65_536;

/// How many times in a minute a connection's leases are kept anew.
/// Each is a write every link then carries, unpaced, so a session
/// that says another list as fast as it is answered would keep the
/// node and its links at nothing else. A harness says them as they
/// change, which is as a person's work changes files.
const KEPT_A_MINUTE: usize = 60;

/// What a connection has said of its session's leases.
#[derive(Default)]
pub(super) struct Leased {
    /// The leases the node last kept for the session the connection
    /// holds, none where it kept none: what it lets go with the
    /// presence, and what said again is kept already.
    wrote: Option<Vec<Value>>,
    /// When the minute its kept asks are counted in began, and how
    /// many it has kept in it.
    kept: Option<(Instant, usize)>,
    /// Whether the log has said one was refused in this minute.
    told: bool,
}

impl Leased {
    /// Counts one more ask kept `now`, or says how long until another
    /// may be, where [`KEPT_A_MINUTE`] were kept in this minute, and
    /// whether that is the first refused in it, which the log says.
    fn keeps(&mut self, now: Instant) -> Result<(), (Duration, bool)> {
        const MINUTE: Duration = Duration::from_secs(60);
        match &mut self.kept {
            Some((began, kept)) if now.saturating_duration_since(*began) < MINUTE => {
                if *kept >= KEPT_A_MINUTE {
                    let wait = MINUTE.saturating_sub(now.saturating_duration_since(*began));
                    return Err((wait, !std::mem::replace(&mut self.told, true)));
                }
                *kept += 1;
            }
            kept => {
                *kept = Some((now, 1));
                self.told = false;
            }
        }
        Ok(())
    }
}

/// The leases `said` holds, where they are what a session may say it
/// holds. Refused whole otherwise, since a list kept in part would
/// say the session holds what it doesn't.
fn bounded(said: &Value) -> Result<&[Value], String> {
    let Some(leases) = said.as_array() else {
        return Err("leases are a list of the leases a session holds".to_owned());
    };
    if leases.len() > MOST_LEASES {
        return Err(format!(
            "a session holds at most {MOST_LEASES} leases, and this says {}",
            leases.len()
        ));
    }
    let mut all = 0;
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
        all += long;
    }
    if all > MOST_BYTES {
        return Err(format!(
            "a session's leases are at most {MOST_BYTES} bytes in all, and these are {all}"
        ));
    }
    Ok(leases)
}

impl Holdings {
    /// What connection `id` has said of its session's leases, as
    /// `read` reads or changes it; none where the connection is gone.
    fn leased<T>(&self, id: u64, read: impl FnOnce(&mut Leased) -> T) -> Option<T> {
        let mut held = self.lock();
        held.connections
            .get_mut(&id)
            .map(|connection| read(&mut connection.leased))
    }
}

impl<S: Store> Present<'_, S> {
    /// Keeps `said` as the whole of what the session this connection
    /// holds has leased, or lets its holding go where it says none.
    /// The node writes it as the session's own on this machine
    /// ([`Store::put_own_leases`]); what the leases say of whose
    /// they are counts for nothing, since the connection says whose,
    /// and the node vouches for nothing else in them. A list said
    /// again as it was kept is kept already, and writes nothing.
    pub(super) fn lease(&self, said: &Value) -> Reply {
        let holding = self
            .holdings
            .of(self.id)
            .ok_or_else(|| "no presence is held on this connection".to_owned())?;
        let leases = bounded(said)?;
        let kept = |leased: &mut Leased| leased.wrote.as_deref() == Some(leases);
        if self.holdings.leased(self.id, kept) == Some(true) {
            return Ok(Said::Leased);
        }
        let session = &holding.session;
        let paced = |leased: &mut Leased| leased.keeps(Instant::now());
        if let Some(Err((wait, first))) = self.holdings.leased(self.id, paced) {
            if first {
                said!(
                    "a worker's session {session} said its leases more than \
                     {KEPT_A_MINUTE} times in a minute, so they aren't kept again for {} s",
                    wait.as_secs() + 1
                );
            }
            return Err(format!(
                "a connection's leases are kept at most {KEPT_A_MINUTE} times a minute, \
                 so say them again in {} s",
                wait.as_secs() + 1
            ));
        }
        (self.shared.store)
            .put_own_leases(session, leases)
            .map_err(|error| format!("the leases of {session} aren't kept: {error}"))?;
        let wrote = Some(leases.to_vec());
        self.holdings.leased(self.id, |leased| leased.wrote = wrote);
        Ok(Said::Leased)
    }

    /// Lets go the holding of `session`, which this connection held,
    /// as its presence is let go, where the node wrote it and it
    /// stands as written ([`Store::let_go_own_leases`]): a connection
    /// that said no leases leaves a holding as it stands, since a
    /// harness from before the ask writes its own.
    pub(super) fn unlease(&self, session: &str) {
        let wrote = self.holdings.leased(self.id, |leased| leased.wrote.take());
        if let Some(wrote) = wrote.flatten()
            && let Err(error) = self.shared.store.let_go_own_leases(session, &wrote)
        {
            said!("a worker's leases of {session} couldn't be let go: {error}");
        }
    }
}
