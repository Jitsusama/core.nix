//! A pi host's word for its spawner, as the node takes it
//! ([`crate::wire::Request::Spawned`]), kept out of `mod.rs` for that
//! file's length.

use std::sync::Arc;

use super::{Shared, asker};
use crate::store::Store;
use crate::wire::{Reply, Response};

impl<S: Store> Shared<S> {
    /// Takes a pi host's word, the host being the process at the other
    /// end, that its child `spawner` serves `session`, as
    /// [`asker::Spawners::register`] takes it. A refusal is said on the
    /// node's stderr too, since a host refused may be a command trying:
    /// once for each reason, its digits aside, and again an hour on, as
    /// [`asker::Spawners::first_refusal`] keeps them, so new speakers say
    /// nothing more. The session the host named leads the line, as a
    /// refusal names one ([`asker::host::named`]), since anyone may name
    /// one; the one reason that names a session says it so as it is made.
    pub(super) async fn spawned(&self, spawner: (i32, u64), session: String) -> Reply {
        // A session's id is far shorter; one longer is refused before
        // anything is weighed.
        const LONGEST: usize = 256;
        if session.len() > LONGEST {
            return Err(format!("a session is named in at most {LONGEST} bytes"));
        }
        let claims = self.claims();
        let (host, processes, hosts, logs, spawners) = (
            (self.client, self.client_started),
            self.processes.clone(),
            self.hosts.clone(),
            self.logs.clone(),
            Arc::clone(&self.spawners),
        );
        let said = asker::host::named(&session);
        let registered = tokio::task::spawn_blocking(move || {
            // What it says names sessions any presence may name, so it
            // is left out of the reason.
            let owners = asker::proved(&claims, &processes, &hosts, &logs).map_err(|_| {
                "who owns the sessions here can't be told, so no spawner is told".to_owned()
            })?;
            spawners.register(host, spawner, &session, &processes, &owners, &claims)
        })
        .await
        .map_err(|error| format!("the spawner couldn't be told: {error}"))?;
        if let Err(why) = &registered {
            // No reason names the session asked for, which a speaker
            // chooses, so speakers that come and go each say no more.
            if self.spawners.first_refusal(why, std::time::Instant::now()) {
                said!("mycelium: a spawner for {said} isn't taken: {why}");
            }
        }
        registered.map(|()| Response::Spawned)
    }
}
