//! The threads a served socket runs on, and what begins each: one that
//! takes connections, one a connection, one that writes each
//! connection's lines and one a slow ask. The system can refuse a
//! thread, as it does a process past its account's limit, and what is
//! begun here says so rather than bringing its program down: a caller
//! is no reason for a daemon, or the window a person types in, to end.

use std::os::unix::net::UnixListener;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use super::hang_up::{Peer, pid_of};
use super::{ACCEPT_BACKOFF, Shared, serve};

/// What a thread is begun to do.
pub(super) type Work = Box<dyn FnOnce() + Send>;

/// What begins a thread of this name to do that work, or says that the
/// system refused one. A case gives its own, to refuse where it likes.
pub(super) type Start = Box<dyn Fn(&'static str, Work) -> std::io::Result<()> + Send + Sync>;

/// How long after a hang-up for want of a thread is said before another
/// is. An account at its limit refuses every caller, and one that asks
/// again is refused as often as the loop takes it: the journal is told
/// the one fact once a minute, and then how many more there were.
const EVERY: Duration = Duration::from_secs(60);

/// When a hang-up for want of a thread was last said, and how many
/// have gone unsaid since.
#[derive(Default)]
pub(super) struct Refused(Mutex<(Option<Instant>, u64)>);

impl Refused {
    /// How many went unsaid since the last that was said, where one is
    /// due at `now`; where none is, this one is counted unsaid.
    fn due(&self, now: Instant) -> Option<u64> {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let (last, unsaid) = &mut *held;
        if last.is_some_and(|last| now.saturating_duration_since(last) < EVERY) {
            *unsaid += 1;
            return None;
        }
        *last = Some(now);
        Some(std::mem::take(unsaid))
    }
}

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
    /// the system refused a thread it needed: once a minute at most,
    /// and then how many like it went unsaid since the last.
    pub(super) fn threadless(&self, peer: &Peer, now: Instant) {
        if let Some(unsaid) = self.refused.due(now) {
            self.say_threadless(peer, unsaid);
        }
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
