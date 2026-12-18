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
//! moves, and counts the moves that leave it one ([`Moved::moves`]).
//! It is asked rather than listened for: what tells of each change
//! is one kind of socket on Linux and another on a Mac, where the
//! asking is the same few calls on both, sends nothing, and is late
//! by three seconds while the node's one thread is free to look.
//! A kernel that can't be asked, as one whose machine is out of
//! files can't, has said nothing: what it said last stands, and
//! that is no move.
//!
//! A move is the kernel choosing another address to send from, and
//! many a move leaves every path standing: a wired address joining
//! a wireless one, a temporary address renewed. So nothing ends by
//! a move alone. At each, a link its node keeps is asked for a word
//! ([`Moved::minds`]), and only one that says nothing in the
//! [`WORD_WITHIN`] after its link has written that ask is ended, to
//! be dialled again, at its next read (`path`). A machine
//! with no way to anywhere far, as one on a network with no gateway
//! is, says no address at every look and so counts no move: its
//! links stand as they did before any of this.

mod minding;
mod path;

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket};
use std::sync::Arc;
use std::time::Duration;
use std::{fmt, io};

use tokio::sync::watch;
use tokio::time::Instant;

pub use self::minding::{Minding, WORD_WITHIN};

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
    /// What the kernel says now, where it said `last` before. A kind
    /// it can't be asked of, as on a machine out of files, stands
    /// as `last` held it: an asking that failed tells of no move.
    /// So a machine that has none of a kind keeps none of it.
    #[must_use]
    pub fn now(last: Self) -> Self {
        Self::by(last, sends_from)
    }

    /// As [`Self::now`], by what `asked` answers of the address a
    /// socket is bound to and the far one it would send to.
    fn by(last: Self, asked: impl Fn(IpAddr, IpAddr) -> io::Result<Option<IpAddr>>) -> Self {
        Self {
            v4: asked(IpAddr::V4(Ipv4Addr::UNSPECIFIED), FAR_V4).unwrap_or(last.v4),
            v6: asked(IpAddr::V6(Ipv6Addr::UNSPECIFIED), FAR_V6).unwrap_or(last.v6),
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
/// answers which of the machine's addresses that leaves from. A
/// socket the kernel won't point at `far` is its answer that no way
/// leads there.
///
/// # Errors
///
/// Where the kernel can't be asked: no socket is to be had bound to
/// `near`, as on a machine out of files or one that holds no such
/// address, or the socket won't say where it is bound.
fn sends_from(near: IpAddr, far: IpAddr) -> io::Result<Option<IpAddr>> {
    let socket = UdpSocket::bind(SocketAddr::new(near, 0))?;
    if socket.connect(SocketAddr::new(far, 9)).is_err() {
        return Ok(None);
    }
    let from = socket.local_addr()?.ip();
    Ok((!from.is_unspecified()).then_some(from))
}

/// How often this machine's addresses have moved to where it has one
/// to send from, since its node started, and when they last did. One
/// for the node: every copy counts and reads the same.
#[derive(Debug, Clone, Default)]
pub struct Moved(Arc<(watch::Sender<u64>, watch::Sender<Option<Instant>>)>);

impl Moved {
    /// The count of moves, which whoever holds it is woken by.
    #[must_use]
    pub fn moves(&self) -> watch::Receiver<u64> {
        self.0.0.subscribe()
    }

    /// When the last move was counted ([`super::budget::STOOD_STILL`]):
    /// none while the machine has no address to send from, or has
    /// had the one it started with ever since.
    #[must_use]
    pub fn last(&self) -> Option<Instant> {
        *self.0.1.borrow()
    }

    /// Watches this machine's addresses until what is returned is
    /// dropped, as the kernel says them ([`Sends::now`]). A node
    /// watches once: every watch counts each move it sees, so a
    /// second would count each twice.
    #[must_use]
    pub fn watch(&self) -> Watching {
        self.watch_by(Sends::now, LOOKED_EVERY)
    }

    /// Watches what `sends` says every `every`, handed what it said
    /// the time before: each answer other than that one is a move,
    /// said in the log, and counted where it leaves the machine an
    /// address to send from. A move to none is counted when an
    /// address is back, the same or another: no path can be asked
    /// after while there is none to ask over, and one that comes
    /// back as it was should find its links standing. The first
    /// answer, taken as the watch is asked for, is where the machine
    /// stands, and no move: the watch says it in the log as it first
    /// looks, so one that sees nothing is told from a machine that
    /// never moved. Open to the crate for a test to say the
    /// addresses itself.
    pub(crate) fn watch_by(
        &self,
        sends: impl Fn(Sends) -> Sends + Send + 'static,
        every: Duration,
    ) -> Watching {
        let moved = Arc::clone(&self.0);
        let mut from = sends(Sends::default());
        Watching(tokio::spawn(async move {
            said!("this machine's own addresses are watched: it sends from {from}");
            let mut looking = tokio::time::interval(every);
            looking.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
            loop {
                looking.tick().await;
                let now = sends(from);
                if now == from {
                    continue;
                }
                said!(
                    "this machine's own addresses moved: it sends from {now} now, where it \
                     sent from {from}"
                );
                let back = (now != Sends::default()).then(Instant::now);
                moved.1.send_replace(back);
                if back.is_some() {
                    moved.0.send_modify(|moves| *moves += 1);
                }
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
    use std::sync::{Mutex, OnceLock};

    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::sync::mpsc;

    use super::*;
    use crate::link::dial::Connection;
    use crate::link::starts::{Ask, Asks};

    mod asked;
    mod kernel;
    mod unjudged;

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
        let sends = move |_| *said.lock().expect("what it sends from");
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
        let said = Arc::new(Mutex::new(at([192, 0, 2, 9])));
        let (_watching, mut moves) = watched(&said);
        tokio::time::sleep(Duration::from_secs(5)).await;
        assert_eq!(
            (*moves.borrow_and_update(), said_moved().len()),
            (0, 0),
            "where the machine stands as the watch starts is no move"
        );
        *said.lock().expect("what it sends from") = at([192, 0, 2, 5]);
        tokio::time::sleep(Duration::from_secs(5)).await;
        assert_eq!(
            said_moved(),
            [
                "this machine's own addresses moved: it sends from 192.0.2.5 now, where it sent \
                 from 192.0.2.9"
            ],
            "said once, however often it is looked at after"
        );
        assert!(moves.has_changed().expect("the watch stands"));
        assert_eq!(*moves.borrow_and_update(), 1);
    }

    #[tokio::test(start_paused = true)]
    async fn an_address_lost_and_found_again_is_said_twice_and_counted_once() {
        let said = Arc::new(Mutex::new(at([192, 0, 2, 9])));
        let (_watching, moves) = watched(&said);
        *said.lock().expect("what it sends from") = Sends::default();
        tokio::time::sleep(Duration::from_secs(2)).await;
        *said.lock().expect("what it sends from") = at([192, 0, 2, 9]);
        tokio::time::sleep(Duration::from_secs(2)).await;
        assert_eq!(
            said_moved(),
            [
                "this machine's own addresses moved: it sends from no address now, where it \
                 sent from 192.0.2.9",
                "this machine's own addresses moved: it sends from 192.0.2.9 now, where it \
                 sent from no address",
            ]
        );
        assert_eq!(
            *moves.borrow(),
            1,
            "counted once an address is back, since nothing can be asked over none"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_watch_dropped_looks_no_more() {
        let said = Arc::new(Mutex::new(at([192, 0, 2, 9])));
        let (watching, moves) = watched(&said);
        tokio::time::sleep(Duration::from_secs(2)).await;
        drop(watching);
        *said.lock().expect("what it sends from") = at([192, 0, 2, 5]);
        tokio::time::sleep(Duration::from_secs(5)).await;
        assert_eq!((*moves.borrow(), said_moved().len()), (0, 0));
    }

    /// A link to wren over a pipe, minded as skiff's node minds one
    /// it keeps, whose way pins the name wren where `named`.
    struct Minded {
        /// What skiff sends from, as its kernel would say.
        sends: Arc<Mutex<Sends>>,
        /// Wren's end of the pipe.
        far: tokio::io::DuplexStream,
        /// How the link's reading ended, once it has, with all it
        /// read first.
        read: tokio::task::JoinHandle<(Vec<u8>, io::Result<usize>)>,
        /// What skiff's end of the link writes through.
        writing: Box<dyn tokio::io::AsyncWrite + Unpin + Send>,
        /// What skiff's node asks of wren through this link.
        asks: Asks,
        minding: Option<Minding>,
        _watching: Watching,
    }

    /// A link as [`Minded`] has it, with what skiff's end reads
    /// through left for the test to read by.
    fn linked(named: bool) -> (Minded, Box<dyn tokio::io::AsyncRead + Unpin + Send>) {
        let (near, far) = tokio::io::duplex(64);
        let (reading, writing) = tokio::io::split(near);
        let mut connection = Connection {
            reading: Box::new(reading),
            writing: Box::new(writing),
            keep: Box::new(()),
            said: None,
            releases: false,
            worker: false,
            keeps_copies: None,
            named: named.then(|| Arc::new(OnceLock::from("wren".to_owned()))),
            booked: None,
            lined: None,
            way: Some("provider wren".to_owned()),
            reached: None,
            hello_within: None,
        };
        let sends = Arc::new(Mutex::new(at([192, 0, 2, 9])));
        let (moved, said, asks) = (Moved::default(), Arc::clone(&sends), Asks::default());
        let sent = move |_| *said.lock().expect("what it sends from");
        let watching = moved.watch_by(sent, Duration::from_secs(1));
        let minding = moved.minds_by(&mut connection, asks.clone());
        let link = Minded {
            sends,
            far,
            read: tokio::spawn(std::future::pending()),
            writing: connection.writing,
            asks,
            minding: Some(minding),
            _watching: watching,
        };
        (link, connection.reading)
    }

    fn minded(named: bool) -> Minded {
        let (mut link, mut reading) = linked(named);
        link.read = tokio::spawn(async move {
            let mut all = Vec::new();
            let ended = reading.read_to_end(&mut all).await;
            (all, ended)
        });
        link
    }

    impl Minded {
        /// Skiff's addresses move, and `after` passes.
        async fn moves(&self, after: Duration) {
            *self.sends.lock().expect("what it sends from") = at([192, 0, 2, 5]);
            tokio::time::sleep(after).await;
        }

        /// Takes the ask of wren as the link's loop would, and writes
        /// a frame as the loop does for it.
        async fn frames(&mut self, asked: &mut mpsc::UnboundedReceiver<Ask>) -> Ask {
            let mut ask = asked.try_recv().expect("wren is asked for a word");
            self.writing
                .write_all(b"an ask\n")
                .await
                .expect("the ask is written");
            if let Some(written) = ask.written.take() {
                let _ = written.send(());
            }
            ask
        }

        /// Whether the link's reading has ended, a moment given it.
        async fn ended(&self) -> bool {
            tokio::time::sleep(Duration::from_millis(1)).await;
            self.read.is_finished()
        }
    }

    /// How wren's words are taken to join from skiff: as they are.
    fn there() -> crate::link::starts::There {
        Arc::new(|_: &str, words: &[String]| words.to_vec())
    }

    #[tokio::test(start_paused = true)]
    async fn a_link_silent_for_ten_seconds_after_a_move_fails_as_a_path_timed_out() {
        let mut link = minded(true);
        let (mut asked, _reaching) = link.asks.reach("wren", there());
        tokio::time::sleep(Duration::from_secs(60)).await;
        assert!(
            !link.ended().await && asked.try_recv().is_err(),
            "nothing is asked and nothing ends while the addresses stand"
        );
        link.moves(Duration::from_secs(2)).await;
        let ask = link.frames(&mut asked).await;
        assert!(matches!(ask.asked, crate::link::starts::Asked::Stood));
        tokio::time::sleep(Duration::from_secs(8)).await;
        assert!(!link.ended().await, "it has ten seconds to say anything");
        let ended = tokio::time::timeout(Duration::from_secs(3), &mut link.read).await;
        let (read, ended) = ended
            .expect("the reading ends as the ten seconds do")
            .expect("the reading ends");
        let error = ended.expect_err("the reading fails");
        assert_eq!(
            (error.kind(), error.to_string(), read),
            (
                io::ErrorKind::TimedOut,
                "wren was asked for a word because this machine's own addresses moved, and \
                 said nothing in the 10s after, so the path to it is taken as gone"
                    .to_owned(),
                Vec::new()
            )
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_link_asked_and_silent_is_ended_within_a_second_of_its_ten() {
        let mut link = minded(true);
        let (mut asked, _reaching) = link.asks.reach("wren", there());
        link.moves(Duration::from_secs(2)).await;
        let _ask = link.frames(&mut asked).await;
        let ended = tokio::time::timeout(Duration::from_secs(11), &mut link.read).await;
        assert!(
            matches!(ended, Ok(Ok((_, Err(_))))),
            "the ask was written and wren said nothing, so the reading failed within eleven \
             seconds: {ended:?}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_link_that_says_anything_in_the_ten_seconds_stands_though_no_answer_came() {
        let mut link = minded(true);
        let (mut asked, _reaching) = link.asks.reach("wren", there());
        link.moves(Duration::from_secs(2)).await;
        let _ask = link.frames(&mut asked).await;
        tokio::time::sleep(Duration::from_secs(3)).await;
        link.far
            .write_all(b"a word\n")
            .await
            .expect("wren says one");
        tokio::time::sleep(Duration::from_secs(60)).await;
        assert!(
            !link.ended().await,
            "its path carried a word since the move"
        );
        link.far.shutdown().await.expect("wren closes");
        let (read, ended) = link.read.await.expect("the reading ends");
        assert_eq!(
            (read, ended.ok()),
            (b"a word\n".to_vec(), Some(7)),
            "and all wren said was read as it came"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_link_whose_ask_is_answered_stands_and_is_asked_again_at_the_next_move() {
        let mut link = minded(true);
        let (mut asked, _reaching) = link.asks.reach("wren", there());
        for last in [5, 7] {
            *link.sends.lock().expect("what it sends from") = at([192, 0, 2, last]);
            tokio::time::sleep(Duration::from_secs(2)).await;
            let ask = link.frames(&mut asked).await;
            let _ = ask
                .answer
                .send(Err("wren keeps no word of a take".to_owned()));
            tokio::time::sleep(Duration::from_secs(60)).await;
            assert!(!link.ended().await, "a refusal is an answer, and a word");
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_link_no_ask_crosses_stands_as_it_did() {
        // No link reaches wren for skiff's asks, so the ask ends at
        // once and unanswered; and a way that pins no name is minded
        // by nothing at all.
        for named in [true, false] {
            let mut link = minded(named);
            link.moves(Duration::from_secs(2)).await;
            link.writing
                .write_all(b"a frame\n")
                .await
                .expect("the link writes on");
            tokio::time::sleep(Duration::from_secs(60)).await;
            assert!(!link.ended().await, "named: {named}");
        }
    }

    #[tokio::test(start_paused = true)]
    async fn an_ask_its_link_has_yet_to_write_is_no_silence_of_the_far_machines() {
        let link = minded(true);
        let (mut asked, _reaching) = link.asks.reach("wren", there());
        link.moves(Duration::from_secs(120)).await;
        assert!(
            !link.ended().await,
            "the link's loop is at other work and wrote nothing, so wren was asked nothing yet"
        );
        assert!(
            asked.try_recv().is_ok(),
            "the ask waits for the link to take it"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_write_that_is_not_the_asks_is_no_asking_of_the_far_machine() {
        let mut link = minded(true);
        let (mut asked, _reaching) = link.asks.reach("wren", there());
        link.moves(Duration::from_secs(2)).await;
        // The link's loop is held at a share, and says what its
        // machine is meanwhile, the ask still in its queue.
        link.writing
            .write_all(b"a machine\n")
            .await
            .expect("the link writes on");
        tokio::time::sleep(Duration::from_secs(60)).await;
        assert!(
            !link.ended().await && asked.try_recv().is_ok(),
            "wren was asked nothing yet, whatever else the link wrote"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn an_ask_framed_long_after_the_move_still_ends_a_link_that_stays_silent() {
        let mut link = minded(true);
        let (mut asked, _reaching) = link.asks.reach("wren", there());
        link.moves(Duration::from_secs(40)).await;
        let _ask = link.frames(&mut asked).await;
        let ended = tokio::time::timeout(Duration::from_secs(11), &mut link.read).await;
        assert!(
            matches!(ended, Ok(Ok((_, Err(_))))),
            "wren was asked at last and said nothing in the ten seconds after: {ended:?}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_held_write_fails_for_no_path_a_read_has_yet_to_judge() {
        let (mut link, mut reading) = linked(true);
        let (mut asked, _reaching) = link.asks.reach("wren", there());
        link.moves(Duration::from_secs(2)).await;
        let _ask = link.frames(&mut asked).await;
        tokio::time::sleep(Duration::from_secs(7)).await;
        link.far
            .write_all(b"a word\n")
            .await
            .expect("wren says one");
        // Skiff's node reads nothing meanwhile, and wren takes
        // nothing, so the pipe fills and the write waits.
        let held = link.writing.write_all(&[0; 256]);
        let wrote = tokio::time::timeout(Duration::from_secs(60), held).await;
        assert!(
            wrote.is_err(),
            "a word waits unread, which only a read can know, so the write waits on: {wrote:?}"
        );
        let mut read = [0; 16];
        assert_eq!(reading.read(&mut read).await.ok(), Some(7));
    }

    #[tokio::test(start_paused = true)]
    async fn a_held_write_fails_once_a_read_has_judged_its_path_gone() {
        let (mut link, mut reading) = linked(true);
        let (mut asked, _reaching) = link.asks.reach("wren", there());
        link.moves(Duration::from_secs(2)).await;
        let _ask = link.frames(&mut asked).await;
        // Wren takes nothing, so the pipe fills and the write waits,
        // in a task of its own as the link's loop is.
        let mut writing = std::mem::replace(&mut link.writing, Box::new(tokio::io::sink()));
        let mut held = tokio::spawn(async move { writing.write_all(&[0; 256]).await });
        let wrote = tokio::time::timeout(Duration::from_secs(20), &mut held).await;
        assert!(
            wrote.is_err(),
            "the ten seconds are past, but no read has judged the path: {wrote:?}"
        );
        let mut read = [0; 16];
        let judged = reading.read(&mut read).await;
        assert_eq!(
            judged.err().map(|failed| failed.kind()),
            Some(io::ErrorKind::TimedOut),
            "a read finds nothing waiting"
        );
        let wrote = tokio::time::timeout(Duration::from_secs(1), &mut held).await;
        assert!(
            matches!(&wrote, Ok(Ok(Err(failed))) if failed.kind() == io::ErrorKind::TimedOut),
            "and the write that waited is woken to fail with it: {wrote:?}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn an_ask_its_link_lets_go_unwritten_is_put_once_more() {
        let mut link = minded(true);
        let (mut asked, _reaching) = link.asks.reach("wren", there());
        link.moves(Duration::from_secs(2)).await;
        drop(asked.try_recv().expect("wren is asked for a word"));
        tokio::time::sleep(Duration::from_secs(1)).await;
        let _ask = link.frames(&mut asked).await;
        let ended = tokio::time::timeout(Duration::from_secs(11), &mut link.read).await;
        assert!(
            matches!(ended, Ok(Ok((_, Err(_))))),
            "wren was asked once more, and said nothing in the ten seconds after: {ended:?}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn an_ask_written_and_then_let_go_unanswered_is_put_once_more() {
        let mut link = minded(true);
        let (mut asked, _reaching) = link.asks.reach("wren", there());
        link.moves(Duration::from_secs(2)).await;
        drop(link.frames(&mut asked).await);
        tokio::time::sleep(Duration::from_secs(1)).await;
        let _ask = link.frames(&mut asked).await;
        let ended = tokio::time::timeout(Duration::from_secs(11), &mut link.read).await;
        assert!(
            matches!(ended, Ok(Ok((_, Err(_))))),
            "an ask let go is no answer, so wren was asked once more: {ended:?}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn an_ask_let_go_twice_is_put_no_third_time() {
        let link = minded(true);
        let (mut asked, _reaching) = link.asks.reach("wren", there());
        link.moves(Duration::from_secs(2)).await;
        drop(asked.try_recv().expect("wren is asked for a word"));
        tokio::time::sleep(Duration::from_secs(1)).await;
        drop(asked.try_recv().expect("wren is asked once more"));
        tokio::time::sleep(Duration::from_secs(30)).await;
        assert!(
            asked.try_recv().is_err() && !link.ended().await,
            "an ask let go twice is put no third time, and judges nothing of its link"
        );
    }

    // Where wren dialled skiff after skiff's own link was up, wren's
    // link took skiff's asks of wren and can't say when it writes
    // one, so the link skiff keeps went unjudged at a move.
    #[tokio::test(start_paused = true)]
    async fn a_kept_link_is_asked_over_itself_though_another_took_its_machines_asks() {
        let mut link = minded(true);
        let (mut asked, _reaching, _kept) = link.asks.keep("wren", (there(), false.into()));
        let (mut carried, _carrying) = link.asks.reach("wren", there());
        link.moves(Duration::from_secs(2)).await;
        assert!(
            carried.try_recv().is_err(),
            "the link wren dialled is asked for no word"
        );
        let _ask = link.frames(&mut asked).await;
        let ended = tokio::time::timeout(Duration::from_secs(11), &mut link.read).await;
        assert!(
            matches!(ended, Ok(Ok((_, Err(_))))),
            "the link skiff keeps was asked and judged by its own silence: {ended:?}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn an_ask_its_link_refuses_is_put_no_second_time() {
        let link = minded(true);
        let (mut asked, _reaching) = link.asks.reach("wren", there());
        link.moves(Duration::from_secs(2)).await;
        let Ask { answer, .. } = asked.try_recv().expect("wren is asked for a word");
        let _ = answer.send(Err("wren is asked nothing over this link".to_owned()));
        tokio::time::sleep(Duration::from_secs(30)).await;
        assert!(
            asked.try_recv().is_err() && !link.ended().await,
            "a refusal is an answer, so wren is asked no second time and its link stands"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn an_ask_kept_where_nothing_says_it_is_written_is_put_no_second_time() {
        let link = minded(true);
        let (mut asked, _reaching) = link.asks.reach("wren", there());
        link.moves(Duration::from_secs(2)).await;
        let Ask { answer: _held, .. } = asked.try_recv().expect("wren is asked for a word");
        tokio::time::sleep(Duration::from_secs(30)).await;
        assert!(
            asked.try_recv().is_err() && !link.ended().await,
            "the ask is kept, not let go, so wren is asked no second time: its link stands"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_link_left_unjudged_at_a_move_is_said_with_why() {
        let link = minded(true);
        link.moves(Duration::from_secs(2)).await;
        let said = crate::lines::said();
        let unjudged: Vec<_> = (said.iter())
            .filter(|line| line.starts_with("the link to wren "))
            .collect();
        assert_eq!(
            unjudged,
            [
                "the link to wren is not judged at this move of this machine's own addresses, \
              and ends only as any link does: no link reaches wren now"
            ]
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_move_to_no_address_asks_no_link_for_a_word() {
        let link = minded(true);
        let (mut asked, _reaching) = link.asks.reach("wren", there());
        *link.sends.lock().expect("what it sends from") = Sends::default();
        tokio::time::sleep(Duration::from_secs(25)).await;
        assert!(
            asked.try_recv().is_err() && !link.ended().await,
            "no path can answer while this machine has no address to send from"
        );
        *link.sends.lock().expect("what it sends from") = at([192, 0, 2, 9]);
        tokio::time::sleep(Duration::from_secs(2)).await;
        assert!(
            asked.try_recv().is_ok(),
            "wren is asked once an address is back, the same or another"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_word_that_waits_unread_as_the_ten_seconds_end_keeps_its_link() {
        let (mut link, mut reading) = linked(true);
        let (mut asked, _reaching) = link.asks.reach("wren", there());
        link.moves(Duration::from_secs(2)).await;
        let _ask = link.frames(&mut asked).await;
        tokio::time::sleep(Duration::from_secs(7)).await;
        link.far
            .write_all(b"a word\n")
            .await
            .expect("wren says one");
        // Skiff's node stands a while, so nothing reads what came.
        tokio::time::sleep(Duration::from_secs(20)).await;
        let mut read = [0; 16];
        let came = reading.read(&mut read).await;
        assert_eq!(
            came.ok(),
            Some(7),
            "what waited is read first, whatever the path was taken for meanwhile"
        );
        let next = tokio::time::timeout(Duration::from_secs(20), reading.read(&mut read)).await;
        assert!(
            next.is_err(),
            "and the link stands, a word having come since the move: {next:?}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_link_held_in_a_write_fails_there_once_its_path_is_taken_as_gone() {
        let mut link = minded(true);
        let (mut asked, _reaching) = link.asks.reach("wren", there());
        link.moves(Duration::from_secs(2)).await;
        let _ask = link.frames(&mut asked).await;
        // Wren takes nothing, so the pipe fills and the write waits.
        let held = link.writing.write_all(&[0; 256]);
        let wrote = tokio::time::timeout(Duration::from_secs(60), held).await;
        let failed = wrote
            .expect("the write ends within the minute")
            .expect_err("and as a failure, wren having taken none of it");
        assert_eq!(failed.kind(), io::ErrorKind::TimedOut);
    }

    #[tokio::test(start_paused = true)]
    async fn a_link_is_minded_no_longer_than_its_minding_is_kept() {
        let mut link = minded(true);
        let (mut asked, _reaching) = link.asks.reach("wren", there());
        link.moves(Duration::from_secs(2)).await;
        let _ask = link.frames(&mut asked).await;
        drop(link.minding.take());
        tokio::time::sleep(Duration::from_secs(60)).await;
        assert!(
            !link.ended().await,
            "wren was asked and said nothing, and nothing minds it any more"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_word_come_between_the_move_and_the_asks_frame_keeps_its_link() {
        let mut link = minded(true);
        let (mut asked, _reaching) = link.asks.reach("wren", there());
        link.moves(Duration::from_secs(5)).await;
        link.far
            .write_all(b"a word\n")
            .await
            .expect("wren says one");
        tokio::time::sleep(Duration::from_secs(15)).await;
        let _ask = link.frames(&mut asked).await;
        tokio::time::sleep(Duration::from_secs(60)).await;
        assert!(
            !link.ended().await,
            "its path carried a word since the move, though before wren was asked for one"
        );
    }
}
