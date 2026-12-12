//! What a minded link reads and writes through.
//!
//! A link's minding ([`super::Moved::minds`]) can't see into the
//! link's own loop, so it stands at the two ends the loop holds: it
//! counts what comes, and where it takes the path as gone, the
//! link's next read that finds nothing waiting fails as a path that
//! timed out, and with it any write that can't go on.
//!
//! The path is judged where it is read, never by the minding alone
//! and never where it is written. A node's one thread may stand a
//! while, and a word that came meanwhile waits unread: so a read
//! takes what waits first, and a path taken as gone before that word
//! was counted is gone no more. A write knows nothing of what waits
//! to be read, so it fails only once a read has found nothing.

use std::io;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::task::{Context, Poll, Waker};

use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};

/// How a path a minding took as gone stands.
#[derive(Debug)]
enum Gone {
    /// Taken as gone for this, when anything had come this many
    /// times: it holds while that count does, and a read is to
    /// judge it.
    Taken(u64, String),
    /// Judged gone for this by a read that found nothing waiting.
    Judged(String),
}

/// What a link's minding shares with the two ends its link holds.
#[derive(Debug, Default)]
pub(super) struct Path {
    /// How many times anything came over the link.
    arrivals: AtomicU64,
    /// Whether the path is gone, and how far that is settled.
    gone: Mutex<Option<Gone>>,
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

    /// Takes the path as gone for `why`, unless anything has come
    /// since there were `arrivals`: the link's next read that finds
    /// nothing waiting fails, and one waiting now is woken to.
    pub(super) fn taken_as_gone(&self, arrivals: u64, why: String) {
        let mut gone = self.gone.lock().unwrap_or_else(PoisonError::into_inner);
        if !matches!(*gone, Some(Gone::Judged(_))) {
            *gone = Some(Gone::Taken(arrivals, why));
        }
        drop(gone);
        Self::woken(&self.reader);
    }

    /// Wakes the read or write that waits as `waiting`, if one does.
    fn woken(waiting: &Mutex<Option<Waker>>) {
        let waiting = waiting
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(waiting) = waiting {
            waiting.wake();
        }
    }

    /// The failure of a read that found nothing waiting, where the
    /// path is taken as gone and nothing has come since it was. The
    /// path is judged gone by it, and a write that waits is woken to
    /// fail too.
    fn read_as_gone(&self, cx: &Context<'_>) -> Option<io::Error> {
        *self.reader.lock().unwrap_or_else(PoisonError::into_inner) = Some(cx.waker().clone());
        let mut gone = self.gone.lock().unwrap_or_else(PoisonError::into_inner);
        let why = match gone.take()? {
            Gone::Taken(arrivals, why) if arrivals == self.arrivals() => why,
            Gone::Taken(..) => return None,
            Gone::Judged(why) => why,
        };
        *gone = Some(Gone::Judged(why.clone()));
        drop(gone);
        Self::woken(&self.writer);
        Some(io::Error::new(io::ErrorKind::TimedOut, why))
    }

    /// The failure of a write that can't go on, where a read judged
    /// the path gone.
    fn written_as_gone(&self, cx: &Context<'_>) -> Option<io::Error> {
        *self.writer.lock().unwrap_or_else(PoisonError::into_inner) = Some(cx.waker().clone());
        match &*self.gone.lock().unwrap_or_else(PoisonError::into_inner) {
            Some(Gone::Judged(why)) => Some(io::Error::new(io::ErrorKind::TimedOut, why.clone())),
            _ => None,
        }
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
            && let Some(gone) = this.path.read_as_gone(cx)
        {
            return Poll::Ready(Err(gone));
        }
        read
    }
}

/// What a minded link writes through: all it sends, as it goes.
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
        if wrote.is_pending()
            && let Some(gone) = this.path.written_as_gone(cx)
        {
            return Poll::Ready(Err(gone));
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
