//! This machine's own addresses, watched by its node.
//!
//! A link rides a path between two addresses, and a path whose near
//! address leaves, as a dock's does when a laptop is lifted off it,
//! dies unsaid: what was sent goes unanswered and nothing fails. On 8
//! December 2026 a node's links to thirty-odd rooms each stood so
//! until [`super::SILENT_AFTER`] gave it up, and it reached no room
//! for about seven minutes. The kernel knew at once: the address it
//! would send from was another.
//!
//! So a node asks its kernel every [`LOOKED_EVERY`] which address it
//! would send from ([`Sends::now`]), says in its log when the answer
//! moves, and counts the moves for whatever acts on one
//! ([`Moved::moves`]). It is asked rather than listened for: what
//! tells of each change is one kind of socket on Linux and another
//! on a Mac, where the asking is the same few calls on both, sends
//! nothing, and is late by three seconds at the most.

use std::fmt;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket};
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::watch;

/// How often a node asks which addresses its machine would send from.
pub const LOOKED_EVERY: Duration = Duration::from_secs(3);

/// An address no machine holds, kept for documents (RFC 5737): the
/// kernel is asked the way there, which is its way to anywhere far.
const FAR_V4: IpAddr = IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1));

/// As [`FAR_V4`], of the newer addresses (RFC 3849).
const FAR_V6: IpAddr = IpAddr::V6(Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 1));

/// The addresses this machine would send from to somewhere far, one of
/// each kind, none where it has no way there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Sends {
    /// Its older kind of address.
    pub v4: Option<IpAddr>,
    /// Its newer kind.
    pub v6: Option<IpAddr>,
}

impl Sends {
    /// What the kernel says now.
    #[must_use]
    pub fn now() -> Self {
        Self {
            v4: sends_from(IpAddr::V4(Ipv4Addr::UNSPECIFIED), FAR_V4),
            v6: sends_from(IpAddr::V6(Ipv6Addr::UNSPECIFIED), FAR_V6),
        }
    }
}

impl fmt::Display for Sends {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.v4, self.v6) {
            (Some(v4), Some(v6)) => write!(out, "{v4} and {v6}"),
            (Some(one), None) | (None, Some(one)) => write!(out, "{one}"),
            (None, None) => out.write_str("no address"),
        }
    }
}

/// The address the kernel would send from to `far`, out of a socket
/// bound to `near`; none where it has no way there. Nothing is sent:
/// a datagram socket only notes where it would send, and the kernel
/// answers which of the machine's addresses that leaves from.
fn sends_from(near: IpAddr, far: IpAddr) -> Option<IpAddr> {
    let socket = UdpSocket::bind(SocketAddr::new(near, 0)).ok()?;
    socket.connect(SocketAddr::new(far, 9)).ok()?;
    let from = socket.local_addr().ok()?.ip();
    (!from.is_unspecified()).then_some(from)
}

/// How often this machine's addresses have moved since its node
/// started. One for the node: every copy counts and reads the same.
#[derive(Debug, Clone)]
pub struct Moved(Arc<watch::Sender<u64>>);

impl Default for Moved {
    fn default() -> Self {
        Self(Arc::new(watch::channel(0).0))
    }
}

impl Moved {
    /// The count of moves, which whoever holds it is woken by.
    #[must_use]
    pub fn moves(&self) -> watch::Receiver<u64> {
        self.0.subscribe()
    }

    /// Watches this machine's addresses until what is returned is
    /// dropped, as the kernel says them ([`Sends::now`]).
    #[must_use]
    pub fn watch(&self) -> Watching {
        self.watch_by(Sends::now, LOOKED_EVERY)
    }

    /// Watches what `sends` says every `every`: each answer other than
    /// the one before is a move, said in the log and counted. The
    /// first answer, taken as the watch is asked for, is where the
    /// machine stands, and no move. Open to the crate for a test to
    /// say the addresses itself.
    pub(crate) fn watch_by(
        &self,
        sends: impl Fn() -> Sends + Send + 'static,
        every: Duration,
    ) -> Watching {
        let moved = self.0.clone();
        let mut from = sends();
        Watching(tokio::spawn(async move {
            let mut looking = tokio::time::interval(every);
            looking.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
            loop {
                looking.tick().await;
                let now = sends();
                if now == from {
                    continue;
                }
                said!(
                    "this machine's own addresses moved: it sends from {now} now, where it \
                     sent from {from}"
                );
                moved.send_modify(|moves| *moves += 1);
                from = now;
            }
        }))
    }
}

/// A watch of this machine's addresses, which ends as this is dropped.
#[derive(Debug)]
pub struct Watching(tokio::task::JoinHandle<()>);

impl Drop for Watching {
    fn drop(&mut self) {
        self.0.abort();
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    fn at(v4: [u8; 4]) -> Sends {
        Sends {
            v4: Some(IpAddr::V4(Ipv4Addr::from(v4))),
            v6: None,
        }
    }

    /// A watch of what `said` holds, looked at each second, and the
    /// count it keeps.
    fn watched(said: &Arc<Mutex<Sends>>) -> (Watching, watch::Receiver<u64>) {
        let (moved, said) = (Moved::default(), Arc::clone(said));
        let count = moved.moves();
        let sends = move || *said.lock().expect("what it sends from");
        (moved.watch_by(sends, Duration::from_secs(1)), count)
    }

    fn said_moved() -> Vec<String> {
        crate::lines::said()
            .into_iter()
            .filter(|line| line.starts_with("this machine's own addresses moved: "))
            .collect()
    }

    #[tokio::test(start_paused = true)]
    async fn a_move_is_said_once_and_counted_once() {
        let said = Arc::new(Mutex::new(at([10, 0, 0, 9])));
        let (_watching, mut moves) = watched(&said);
        tokio::time::sleep(Duration::from_secs(5)).await;
        assert_eq!(
            (*moves.borrow_and_update(), said_moved().len()),
            (0, 0),
            "where the machine stands as the watch starts is no move"
        );
        *said.lock().expect("what it sends from") = at([10, 0, 0, 5]);
        tokio::time::sleep(Duration::from_secs(5)).await;
        assert_eq!(
            said_moved(),
            [
                "this machine's own addresses moved: it sends from 10.0.0.5 now, where it sent \
                 from 10.0.0.9"
            ],
            "said once, however often it is looked at after"
        );
        assert!(moves.has_changed().expect("the watch stands"));
        assert_eq!(*moves.borrow_and_update(), 1);
    }

    #[tokio::test(start_paused = true)]
    async fn an_address_lost_and_one_found_again_are_each_a_move() {
        let said = Arc::new(Mutex::new(at([10, 0, 0, 9])));
        let (_watching, moves) = watched(&said);
        *said.lock().expect("what it sends from") = Sends::default();
        tokio::time::sleep(Duration::from_secs(2)).await;
        *said.lock().expect("what it sends from") = at([10, 0, 0, 9]);
        tokio::time::sleep(Duration::from_secs(2)).await;
        assert_eq!(
            said_moved(),
            [
                "this machine's own addresses moved: it sends from no address now, where it \
                 sent from 10.0.0.9",
                "this machine's own addresses moved: it sends from 10.0.0.9 now, where it \
                 sent from no address",
            ]
        );
        assert_eq!(*moves.borrow(), 2);
    }

    #[tokio::test(start_paused = true)]
    async fn a_watch_dropped_looks_no_more() {
        let said = Arc::new(Mutex::new(at([10, 0, 0, 9])));
        let (watching, moves) = watched(&said);
        tokio::time::sleep(Duration::from_secs(2)).await;
        drop(watching);
        *said.lock().expect("what it sends from") = at([10, 0, 0, 5]);
        tokio::time::sleep(Duration::from_secs(5)).await;
        assert_eq!((*moves.borrow(), said_moved().len()), (0, 0));
    }

    #[test]
    fn what_a_machine_sends_from_is_said_by_each_kind_it_has() {
        let v6 = IpAddr::V6(Ipv6Addr::new(0xfd00, 0, 0, 0, 0, 0, 0, 5));
        let both = Sends {
            v6: Some(v6),
            ..at([10, 0, 0, 5])
        };
        let newer = Sends {
            v4: None,
            v6: Some(v6),
        };
        assert_eq!(
            [both, at([10, 0, 0, 5]), newer, Sends::default()].map(|sends| sends.to_string()),
            ["10.0.0.5 and fd00::5", "10.0.0.5", "fd00::5", "no address"]
        );
    }

    // The loopback is the one way every machine has, so it is the one
    // the kernel can be shown answering by: nothing listens at the far
    // port, and nothing is sent there.
    #[test]
    fn the_kernel_says_the_address_it_would_send_from_with_nothing_sent() {
        let loopback = IpAddr::V4(Ipv4Addr::LOCALHOST);
        assert_eq!(
            sends_from(IpAddr::V4(Ipv4Addr::UNSPECIFIED), loopback),
            Some(loopback)
        );
    }
}
