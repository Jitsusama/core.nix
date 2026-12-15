//! The threads a served socket runs on, and what begins each: one that
//! takes connections, one a connection, one that writes each
//! connection's lines and one a slow ask. The system can refuse a
//! thread, as it does a process past its account's limit, and what is
//! begun here says so rather than bringing its program down: a caller
//! is no reason for a daemon, or the window a person types in, to end.

use std::os::unix::net::UnixListener;
use std::sync::Arc;
use std::time::Instant;

use super::hang_up::{Peer, pid_of};
use super::{ACCEPT_BACKOFF, Shared, serve};

/// What a thread is begun to do.
pub(super) type Work = Box<dyn FnOnce() + Send>;

/// What begins a thread of this name to do that work, or says that the
/// system refused one. A case gives its own, to refuse where it likes.
pub(super) type Start = Box<dyn Fn(&'static str, Work) -> std::io::Result<()> + Send + Sync>;

impl Shared {
    /// Begins a thread called `name` to do `work`, or says that the
    /// system refused one, the work then dropped undone.
    pub(super) fn started(
        &self,
        name: &'static str,
        work: impl FnOnce() + Send + 'static,
    ) -> std::io::Result<()> {
        let work: Work = Box::new(work);
        match self.start.get() {
            Some(start) => start(name, work),
            None => std::thread::Builder::new()
                .name(name.to_owned())
                .spawn(work)
                .map(drop),
        }
    }

    /// Says, as things stand at `now`, that `peer` was hung up on since
    /// the system refused a thread it needed.
    pub(super) fn threadless(&self, peer: &Peer, _now: Instant) {
        self.say_threadless(peer);
    }

    /// Begins each thread through `start` from then on, as a case that
    /// refuses one does; only the first given is kept.
    #[cfg(test)]
    pub(super) fn starts_by(&self, start: Start) {
        let _ = self.start.set(start);
    }
}

/// Takes each connection on a thread of its own, for as long as the
/// program runs, and tells paced watches on another. A connection the
/// system refuses a thread for is hung up on, and the next waited for
/// as after one that couldn't be taken.
///
/// # Panics
///
/// Where the system refuses either of the two threads begun here, as
/// the program starts: one that can take no connection serves nothing,
/// and ending says so to whatever started it.
pub fn accept(shared: Arc<Shared>, listener: UnixListener) {
    let pacing = Arc::clone(&shared);
    std::thread::spawn(move || pacing.pace());
    std::thread::spawn(move || {
        for (connection, stream) in (1u64..).zip(listener.incoming()) {
            let Ok(stream) = stream else {
                std::thread::sleep(ACCEPT_BACKOFF);
                continue;
            };
            // Read before the connection is handed on: refused a
            // thread, it is dropped with the work, and so hung up on.
            let asked = pid_of(&stream);
            let serving = Arc::clone(&shared);
            let serves = move || serve(&serving, stream, connection);
            if shared.started("connection", serves).is_err() {
                shared.threadless(&Peer::by(connection, asked), Instant::now());
                std::thread::sleep(ACCEPT_BACKOFF);
            }
        }
    });
}
