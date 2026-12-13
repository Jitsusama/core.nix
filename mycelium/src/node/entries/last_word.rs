//! A reader's own words of why it ended: the last line it wrote on
//! its error stream that holds anything, which the node says a
//! reader that ended badly failed with, to its asker and in no log.
//!
//! The stream is read in a task of its own for as long as the
//! reader is answered ([`LastWord`]), so a reader that writes there
//! never waits on the node, and of all it writes one line's end is
//! kept ([`Kept`]). What a reader started may hold the stream open
//! past the reader's end, for good, and may write there for good,
//! so past a bad end the stream is read no later than
//! [`WHY_WITHIN`], whether or not it has more.

use std::time::Duration;

use tokio::io::AsyncReadExt;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use tokio::time::Instant;

/// The most bytes of a line a reader wrote on its error stream
/// that the node keeps, the line's last: the words a reader that
/// ended badly is said to have failed with are no longer, but for
/// the mark of a line cut ([`CUT`]).
const WHY_MOST: usize = 256;

/// What the words open with where they are the end of a longer
/// line, so nobody reads them as the line whole.
const CUT: &str = "...";

/// How long past a reader's bad end the node waits for the reader's
/// error stream to end before it says the reader failed, with what
/// the stream held by then. The stream's end says all was read,
/// and comes with the reader's where nothing else holds the
/// stream; what the reader started may hold it open for good, and
/// a follow that stands has no other clock to end the wait. One
/// second is the least a whole number of them comes to, and loses
/// nothing of the reader's own on a machine however loaded: the
/// reader has ended, so what it wrote is in the stream already,
/// and what the stream holds at that time is still taken
/// ([`LEFT_MOST`]).
pub(super) const WHY_WITHIN: Duration = Duration::from_secs(1);

/// The most bytes the node still takes of a stream it leaves at
/// its time: what a pipe holds as Linux makes one. So all a reader
/// wrote before its end is taken, on a machine too loaded to have
/// read it sooner, and a stream that something writes on without
/// end holds the node no longer than these take to read.
const LEFT_MOST: usize = 64 * 1024;

/// The reading of a reader's error stream, begun with the reader
/// and ended as this is let go.
pub(super) struct LastWord {
    /// Says by when the reading leaves a stream that hasn't ended,
    /// until that is said.
    leave: Option<oneshot::Sender<Instant>>,
    /// The reading, which answers the reader's last words.
    reading: JoinHandle<Option<String>>,
    /// Those words, once the stream was heard out, until they are
    /// said.
    words: String,
}

impl LastWord {
    /// Begins reading what a reader `wrote` on its error stream.
    pub(super) fn of(wrote: Option<tokio::process::ChildStderr>) -> Self {
        let (leave, left) = oneshot::channel();
        let reading = tokio::spawn(last_word(wrote, left));
        Self {
            leave: Some(leave),
            reading,
            words: String::new(),
        }
    }

    /// Hears out the error stream of a reader that has ended badly:
    /// to the stream's end, or to [`WHY_WITHIN`] from now where it
    /// hasn't ended by then.
    pub(super) async fn heard(&mut self) {
        let Some(leave) = self.leave.take() else {
            return;
        };
        // A reading that ended with the stream hears no time.
        let _ = leave.send(Instant::now() + WHY_WITHIN);
        let said = (&mut self.reading).await;
        self.words = said.ok().flatten().unwrap_or_default();
    }

    /// The words a reader that ended badly is said to have failed
    /// with, its own, as a failure ends with them: none where its
    /// stream wasn't heard out or held no line. They are its
    /// asker's alone: a reader's line may name a session or quote
    /// an entry, which no log of the node's holds. Asked again, it
    /// answers none.
    pub(super) fn said(&mut self) -> String {
        std::mem::take(&mut self.words)
    }
}

impl Drop for LastWord {
    fn drop(&mut self) {
        // What outlived its group may hold that stream open for good.
        self.reading.abort();
    }
}

/// The last line a reader wrote on its error stream that holds
/// anything, kept as the stream is read: a line's last
/// [`WHY_MOST`] bytes and no more of the stream, however much the
/// reader writes there.
#[derive(Default)]
struct Kept {
    /// The last [`WHY_MOST`] bytes of the line being read.
    line: Vec<u8>,
    /// Whether that line is longer than what is kept of it.
    cut: bool,
    /// The last line ended that held anything, as it is said.
    last: Option<String>,
}

impl Kept {
    /// Takes `bytes`, the stream's next.
    fn take(&mut self, bytes: &[u8]) {
        for part in bytes.split_inclusive(|byte| *byte == b'\n') {
            let (line, ends) = match part.split_last() {
                Some((b'\n', line)) => (line, true),
                _ => (part, false),
            };
            self.line.extend_from_slice(line);
            let over = self.line.len().saturating_sub(WHY_MOST);
            self.line.drain(..over);
            self.cut |= over > 0;
            if ends {
                self.ends();
            }
        }
    }

    /// Ends the line being read, which is the last where it holds
    /// anything: one cut opens with [`CUT`], past what a character
    /// the cut fell within left of it.
    fn ends(&mut self) {
        let within = |byte: &&u8| self.cut && **byte & 0xC0 == 0x80;
        let whole = self.line.iter().take_while(within).count();
        let line = String::from_utf8_lossy(&self.line[whole..]);
        let line = line.trim();
        if !line.is_empty() {
            let cut = if self.cut { CUT } else { "" };
            self.last = Some(format!("{cut}{line}"));
        }
        self.line.clear();
        self.cut = false;
    }

    /// The words a failure ends with: the last line that held
    /// anything, the one the stream ended within among them.
    fn said(mut self) -> Option<String> {
        self.ends();
        self.last.map(|last| format!(": {last}"))
    }
}

/// Reads what a reader `wrote` on its error stream to that
/// stream's end, as it comes, so a reader that writes there never
/// waits on the node, and keeps its last line ([`Kept`]). Answers
/// that line, the last that holds anything, as the words a
/// failure ends with: the reader's own of why it ended, which
/// until the change after 12 December 2026 the node never read.
/// Once `leave` says a time, the stream is read no later than that
/// time, which is looked at before the stream is, so a stream that
/// always has more is left all the same. What the stream holds at
/// that time is still taken, a pipe's worth at the most
/// ([`LEFT_MOST`]), with nothing waited for.
async fn last_word(
    wrote: Option<tokio::process::ChildStderr>,
    leave: oneshot::Receiver<Instant>,
) -> Option<String> {
    let (mut wrote, mut kept, mut piece) = (wrote?, Kept::default(), [0; 1024]);
    let left = async {
        // With nobody left to say a time, nobody waits for the words.
        if let Ok(by) = leave.await {
            tokio::time::sleep_until(by).await;
        }
    };
    tokio::pin!(left);
    loop {
        let read = tokio::select! {
            biased;
            () = &mut left => break,
            read = wrote.read(&mut piece) => read,
        };
        let Ok(read @ 1..) = read else {
            return kept.said();
        };
        kept.take(&piece[..read]);
    }
    let mut taken = 0;
    while taken < LEFT_MOST {
        let read = tokio::select! {
            biased;
            read = wrote.read(&mut piece) => read,
            () = std::future::ready(()) => break,
        };
        let Ok(read @ 1..) = read else {
            break;
        };
        kept.take(&piece[..read]);
        taken += read;
    }
    kept.said()
}
