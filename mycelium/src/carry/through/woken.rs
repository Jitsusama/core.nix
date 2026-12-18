//! What ends a look's sleep sooner as a carry waits for the
//! sessions it started to run: its machine's node saying that one
//! runs where it was started.
//!
//! A start comes up on another machine, so nothing lands in the
//! handover here as it does, and the watch the looks keep on that
//! folder hears none of it. The node does hear it: a link brings
//! it each session's presence on the other machine, and it says
//! each change of a session down every watch a client keeps on
//! its socket. So as the wait for the starts begins the hands ask
//! their node for such a watch, and a look's sleep ends the moment
//! the watch says a session they started runs, or is parked, on
//! the machine it was started on. The look after reads the node's
//! sessions as every look does and judges by them alone: what the
//! watch says only ends a sleep.
//!
//! The looks go on beside the watch at their own pace. They alone
//! find a start that runs where no watch says it: at a socket that
//! serves none, and once a watch has ended.

use std::collections::BTreeMap;
use std::io::{self, Read as _, Write as _};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use super::looks::{Looks, Woke, ended};
use crate::carry::{parked, runs, session_id};
use crate::record::Session;
use crate::wire::{self, Event, Reply, Request, Response};

/// How much of what a watch says is read at once.
const READ_AT_ONCE: usize = 64 * 1024;

/// The sessions a carry's hands started that no watch has said
/// run, and the watch on their machine's node that says so.
#[derive(Debug, Default)]
pub(super) struct Woken {
    /// The machine each was started on, by the session's id.
    started: BTreeMap<String, String>,
    /// The watch, where one is kept.
    watch: Option<Watch>,
}

impl Woken {
    /// Takes `session` as one these hands started on `to`.
    pub(super) fn started(&mut self, session: &str, to: &str) {
        self.started.insert(session.to_owned(), to.to_owned());
    }

    /// Asks the node at `socket` for a watch of its sessions, where
    /// these hands started any, and waits for nothing it says. A
    /// socket that takes no such ask leaves no watch kept.
    pub(super) fn lay(&mut self, socket: &Path) {
        if !self.started.is_empty() {
            self.watch = Watch::asked(socket).ok();
        }
    }

    /// Sleeps until the wait's next look, as `looks` paces them
    /// ([`Looks::due`]), and says for how long. Where a watch is
    /// kept, the sleep ends as it says a session these hands
    /// started runs, or is parked, on the machine it was started
    /// on. A watch that ends is kept no longer, and the look it
    /// ended in is slept out. Where none is kept the look is
    /// slept as `looks` sleeps one ([`Looks::sleep`]). Once the
    /// watch has said each start runs, there is none left for it
    /// to say, so it is let go.
    pub(super) fn sleep(&mut self, looks: &mut Looks) -> Duration {
        let Some(watch) = &mut self.watch else {
            return looks.sleep();
        };
        let most = looks.due();
        let began = Instant::now();
        let heard = watch.hears(most, &mut self.started);
        if heard.is_none() || self.started.is_empty() {
            self.watch = None;
        }
        match heard {
            Some(true) => ended(Woke::Heard, began.elapsed().min(most)),
            Some(false) => ended(Woke::Slept, most),
            None => {
                thread::sleep(most.saturating_sub(began.elapsed()));
                ended(Woke::Slept, most)
            }
        }
    }
}

/// A watch asked of a node's socket.
#[derive(Debug)]
struct Watch {
    /// The connection it was asked on, which the node says each
    /// change down, a line each.
    says: UnixStream,
    /// What it said last that no line's end has followed.
    kept: Vec<u8>,
    /// Whether the node has said that it watches.
    watching: bool,
}

impl Watch {
    /// Asks the node at `socket` for a watch of every session and
    /// of no message, reading nothing it answers.
    fn asked(socket: &Path) -> io::Result<Self> {
        let mut says = UnixStream::connect(socket)?;
        let watch = Request::Watch(wire::Watch::of(None, 0));
        let mut ask = serde_json::to_vec(&watch).map_err(io::Error::other)?;
        ask.push(b'\n');
        says.write_all(&ask)?;
        Ok(Self {
            says,
            kept: Vec::new(),
            watching: false,
        })
    }

    /// Reads what the watch says for `within` at the longest, and
    /// says whether it said that one of `started` runs or is
    /// parked where it was started ([`named`]): nothing where the
    /// watch ended, as it does where the node hangs up, or answers
    /// the ask otherwise than by watching.
    fn hears(&mut self, within: Duration, started: &mut BTreeMap<String, String>) -> Option<bool> {
        let until = Instant::now() + within;
        let mut read = vec![0; READ_AT_ONCE];
        loop {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Some(false);
            }
            self.says.set_read_timeout(Some(left)).ok()?;
            let count = match self.says.read(&mut read) {
                Ok(0) => return None,
                Ok(count) => count,
                Err(error) => match error.kind() {
                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut => return Some(false),
                    io::ErrorKind::Interrupted => continue,
                    _ => return None,
                },
            };
            let unread = self.kept.len();
            self.kept.extend_from_slice(&read[..count]);
            if self.told(unread, started)? {
                return Some(true);
            }
        }
    }

    /// Reads each whole line kept, the first of which ends at
    /// `unread` or after it, and keeps what follows the last: the
    /// first line a watch says is that it watches, and each after
    /// it a change. Says whether any named one of `started`
    /// ([`named`]), or nothing where the first line says anything
    /// but that the node watches. A line that can't be read as a
    /// change is passed over.
    fn told(&mut self, unread: usize, started: &mut BTreeMap<String, String>) -> Option<bool> {
        let (mut begins, mut sought) = (0, unread);
        let mut any = false;
        while let Some(ends) = self.kept[sought..].iter().position(|byte| *byte == b'\n') {
            let line = &self.kept[begins..sought + ends];
            if self.watching {
                let said = serde_json::from_slice::<Event>(line);
                any |= said.is_ok_and(|event| named(&event, started));
            } else if matches!(
                serde_json::from_slice::<Reply>(line),
                Ok(Ok(Response::Watching))
            ) {
                self.watching = true;
            } else {
                return None;
            }
            begins = sought + ends + 1;
            sought = begins;
        }
        self.kept.drain(..begins);
        Some(any)
    }
}

/// Whether `event` says that a session among `started` runs, or is
/// parked, on the machine it was started on. One it says runs is
/// among them no longer, so a watch says so of each start once,
/// however often a running session's record changes after; one
/// parked stays, since a park may be left from an earlier stay
/// there, and its start may come to run.
fn named(event: &Event, started: &mut BTreeMap<String, String>) -> bool {
    let sessions: &[Session] = match event {
        Event::SessionsChanged { sessions } => sessions,
        Event::SessionChanged { session } => std::slice::from_ref(session.as_ref()),
        _ => return false,
    };
    let mut any = false;
    for session in sessions {
        let Some(id) = session_id(session) else {
            continue;
        };
        if started.get(id) != Some(&session.machine) {
            continue;
        }
        if runs(session) {
            started.remove(id);
            any = true;
        } else if parked(session, None) {
            any = true;
        }
    }
    any
}
