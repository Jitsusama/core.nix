//! A reader's own words of why it ended: the last line it wrote on
//! its error stream, which the node says a reader that ended badly
//! failed with, to its asker and in its log.
//!
//! The stream is read in a task of its own for as long as the
//! reader is answered ([`LastWord`]). What a reader started may
//! hold the stream open past the reader's end, for good, so past a
//! bad end its end is waited for no longer than [`WHY_WITHIN`].

use std::time::Duration;

use tokio::io::AsyncReadExt;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use tokio::time::Instant;

/// The most bytes of what a reader wrote last on its error stream
/// that the node keeps, to say why it ended badly ([`last_word`]).
const WHY_MOST: usize = 256;

/// How long past a reader's bad end the node waits for the reader's
/// error stream to end before it says the reader failed, with what
/// the stream held by then. The stream's end says all was read,
/// and comes with the reader's where nothing else holds the
/// stream; what the reader started may hold it open for good, and
/// a follow that stands has no other clock to end the wait. One
/// second is the least a whole number of them comes to, and loses
/// nothing of the reader's own on a machine however loaded: the
/// reader has ended, so what it wrote is in the stream already,
/// and the reading takes all the stream holds before it leaves
/// ([`last_word`]), whenever it comes to look.
pub(super) const WHY_WITHIN: Duration = Duration::from_secs(1);

/// The reading of a reader's error stream, begun with the reader
/// and ended as this is let go.
pub(super) struct LastWord {
    /// Says by when the reading leaves a stream that hasn't ended,
    /// until that is said.
    leave: Option<oneshot::Sender<Instant>>,
    /// The reading, which answers the reader's last words.
    reading: JoinHandle<Option<String>>,
}

impl LastWord {
    /// Begins reading what a reader `wrote` on its error stream.
    pub(super) fn of(wrote: Option<tokio::process::ChildStderr>) -> Self {
        let (leave, left) = oneshot::channel();
        let reading = tokio::spawn(last_word(wrote, left));
        Self {
            leave: Some(leave),
            reading,
        }
    }

    /// The words a reader that has ended badly is said to have
    /// failed with, its own, or none where it wrote none: once its
    /// error stream has ended, or [`WHY_WITHIN`] from now where it
    /// hasn't by then. Asked again, it answers none.
    pub(super) async fn said(&mut self) -> String {
        let Some(leave) = self.leave.take() else {
            return String::new();
        };
        // A reading that ended with the stream hears no time.
        let _ = leave.send(Instant::now() + WHY_WITHIN);
        let said = (&mut self.reading).await;
        said.ok().flatten().unwrap_or_default()
    }
}

impl Drop for LastWord {
    fn drop(&mut self) {
        // What outlived its group may hold that stream open for good.
        self.reading.abort();
    }
}

/// Reads what a reader `wrote` on its error stream to that
/// stream's end, as it comes, so a reader that writes there never
/// waits on the node, and keeps the last [`WHY_MOST`] bytes. Answers
/// the last line among them that holds anything, as the words a
/// failure ends with: the reader's own of why it ended, which
/// until the change after 12 December 2026 the node never read.
/// Once `leave` says a time, the stream is read no later than that
/// time: what the stream holds is still taken first, so the time
/// leaves unread only what comes after it.
async fn last_word(
    wrote: Option<tokio::process::ChildStderr>,
    leave: oneshot::Receiver<Instant>,
) -> Option<String> {
    let (mut wrote, mut kept, mut piece) = (wrote?, Vec::new(), [0; 1024]);
    let left = async {
        // With nobody left to say a time, nobody waits for the words.
        if let Ok(by) = leave.await {
            tokio::time::sleep_until(by).await;
        }
    };
    tokio::pin!(left);
    loop {
        // The stream first: what it holds is read before the time
        // is looked at.
        let read = tokio::select! {
            biased;
            read = wrote.read(&mut piece) => read,
            () = &mut left => break,
        };
        let Ok(read @ 1..) = read else {
            break;
        };
        kept.extend_from_slice(&piece[..read]);
        kept.drain(..kept.len().saturating_sub(WHY_MOST));
    }
    let kept = String::from_utf8_lossy(&kept);
    let mut lines = kept.lines().rev().map(str::trim);
    (lines.find(|line| !line.is_empty())).map(|last| format!(": {last}"))
}
