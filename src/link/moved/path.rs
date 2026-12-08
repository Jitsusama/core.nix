//! What a minded link reads and writes through.
//!
//! A link's minding ([`super::Moved::minds`]) can't see into the
//! link's own loop, so it stands at the two ends the loop holds: it
//! counts what comes and what is written, and where it takes the
//! path as gone, the link's next read or write that can't go on
//! fails as a path that timed out.
//!
//! The path is judged where it is read, never by the minding alone.
//! A node's one thread may stand a while, and a word that came
//! meanwhile waits unread: so a read takes what waits first, and a
//! path taken as gone before that word was counted is gone no more.

use std::io;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::task::{Context, Poll, Waker};

use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::sync::watch;

/// What a link's minding shares with the two ends its link holds.
#[derive(Debug, Default)]
pub(super) struct Path {
    /// How many times anything came over the link.
    arrivals: AtomicU64,
    /// How many times the link wrote anything.
    writes: watch::Sender<u64>,
    /// Why the path is taken as gone, and how many times anything
    /// had come when it was: it holds while that count does.
    gone: Mutex<Option<(u64, String)>>,
    /// The link, where it waits to read.
    reader: Mutex<Option<Waker>>,
    /// The link, where it waits to write.
    writer: Mutex<Option<Waker>>,
}

impl Path {
    /// How many times anything has come over the link.
    pub(super) fn arrivals(&self) -> u64 {
        self.arrivals.load(Ordering::Relaxed)
    }

    /// The count of the link's writes, which whoever holds it is
    /// woken by.
    pub(super) fn writes(&self) -> watch::Receiver<u64> {
        self.writes.subscribe()
    }

    /// Takes the path as gone for `why`, unless anything has come
    /// since there were `arrivals`: the link's next read or write
    /// that can't go on fails, and one waiting now is woken to.
    pub(super) fn taken_as_gone(&self, arrivals: u64, why: String) {
        *self.gone.lock().unwrap_or_else(PoisonError::into_inner) = Some((arrivals, why));
        for waiting in [&self.reader, &self.writer] {
            let waiting = waiting
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .take();
            if let Some(waiting) = waiting {
                waiting.wake();
            }
        }
    }

    /// The failure of a read or a write that can't go on, where the
    /// path is taken as gone and nothing has come since it was.
    fn gone(&self) -> Option<io::Error> {
        let mut gone = self.gone.lock().unwrap_or_else(PoisonError::into_inner);
        let (arrivals, why) = gone.as_ref()?;
        if *arrivals == self.arrivals() {
            return Some(io::Error::new(io::ErrorKind::TimedOut, why.clone()));
        }
        *gone = None;
        None
    }

    /// The failure of the read or write that waits as `waiting`,
    /// which is woken where the path is taken as gone after this.
    fn gone_to(&self, waiting: &Mutex<Option<Waker>>, cx: &Context<'_>) -> Option<io::Error> {
        *waiting.lock().unwrap_or_else(PoisonError::into_inner) = Some(cx.waker().clone());
        self.gone()
    }
}

/// What a minded link reads through: all its far end sends, as it
/// comes, counted.
pub(super) struct Heard<R> {
    pub(super) reading: R,
    pub(super) path: Arc<Path>,
}

impl<R: AsyncRead + Unpin> AsyncRead for Heard<R> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let this = &mut *self;
        let before = buf.filled().len();
        let read = Pin::new(&mut this.reading).poll_read(cx, buf);
        if buf.filled().len() > before {
            this.path.arrivals.fetch_add(1, Ordering::Relaxed);
        } else if read.is_pending()
            && let Some(gone) = this.path.gone_to(&this.path.reader, cx)
        {
            return Poll::Ready(Err(gone));
        }
        read
    }
}

/// What a minded link writes through: all it sends, each write
/// counted.
pub(super) struct Said<W> {
    pub(super) writing: W,
    pub(super) path: Arc<Path>,
}

impl<W: AsyncWrite + Unpin> AsyncWrite for Said<W> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        let this = &mut *self;
        let wrote = Pin::new(&mut this.writing).poll_write(cx, buf);
        match &wrote {
            Poll::Ready(Ok(_)) => this.path.writes.send_modify(|writes| *writes += 1),
            Poll::Ready(Err(_)) => {}
            Poll::Pending => {
                if let Some(gone) = this.path.gone_to(&this.path.writer, cx) {
                    return Poll::Ready(Err(gone));
                }
            }
        }
        wrote
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.writing).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.writing).poll_shutdown(cx)
    }
}
