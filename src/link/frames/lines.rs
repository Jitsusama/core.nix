//! The reading of the other end's lines and the writing of this
//! end's: the task that reads frames off a link until it ends, and
//! the sending of one, which ends a link that takes none of it.

use crate::link::frames::kinds::Frame;
use crate::link::frames::unread::{Skipped, Unread, say_skipped, unread};
use crate::link::tally::Counted;
use crate::link::{SILENT_AFTER, line, node_away, now, secret};
use crate::store;
use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use tokio::io::AsyncWriteExt;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::mpsc;

/// The task reading a link's frames, stopped when this end of the link is,
/// so the stream it reads is let go with the rest of the link.
pub(in crate::link) struct Reader(
    tokio::task::JoinHandle<()>,
    pub(in crate::link) node_away::StartsRead,
);

impl Drop for Reader {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// Reads the other end's frames in a task of their own, until it leaves or
/// sends a line that isn't one, keeping in `arrived` when the last came
/// and how many frames have: the other end is heard as its words arrive,
/// not only once the link's own work reaches them, which may be held
/// minutes behind a quest it shares. Only a frame read whole is counted,
/// never a read that failed, which is no word of the other end's, nor
/// a line of a kind this end doesn't know, which is skipped: an end
/// that says only such lines is heard, and has taken nothing this end
/// could tell it took. A
/// frame after the hello of a kind this end doesn't know is
/// skipped ([`unread`]), said once a link for each of the first
/// [`SKIPS_SAID`] kinds, and a skipped share is kept in `skipped_shares`,
/// since it may have named a file this end then never hears of. The first
/// line is held to a most length and no line after it ([`line`]).
///
/// [`SKIPS_SAID`]: crate::link::frames::unread::SKIPS_SAID
pub(in crate::link) fn read_frames(
    reading: Box<dyn AsyncRead + Unpin + Send>,
    (arrived, came): (Arc<AtomicI64>, Arc<AtomicU64>),
    skipped_shares: Arc<AtomicBool>,
) -> (mpsc::UnboundedReceiver<io::Result<Frame>>, Reader) {
    let (sender, frames) = mpsc::unbounded_channel();
    let starts = node_away::StartsRead::default();
    let starts_read = starts.clone();
    let task = tokio::spawn(async move {
        let mut lines = line::Lines::new(reading);
        // The machine the first frame named, once one has been read: the
        // hello's own word, before the link admits it, where that is a
        // mesh name. One that isn't is refused and said by nothing
        // ([`shaped`]), so a frame skipped behind it is the other end's.
        let mut greeted: Option<String> = None;
        let mut skipped = Skipped::default();
        loop {
            let line = lines.next_line().await;
            arrived.fetch_max(now(), Ordering::Relaxed);
            let frame = match line {
                // A line that names a secret's value is refused in
                // fixed words where it doesn't read, never in the
                // parser's, which may quote it, and is overwritten
                // either way ([`secret::read`]).
                Ok(Some(line)) if secret::named_in(&line) => secret::read(line),
                Ok(Some(line)) => match serde_json::from_str(&line) {
                    Ok(frame) => Ok(frame),
                    // Before the first frame is read, nothing is skipped.
                    Err(error) => match greeted.as_deref().zip(unread(&line)) {
                        Some((machine, unread)) => {
                            if let Unread::Share(_) = unread {
                                // Set before the next frame is sent on, so
                                // the link reads it by then.
                                skipped_shares.store(true, Ordering::Relaxed);
                            }
                            if let Some(said) = say_skipped(machine, &unread, &mut skipped) {
                                said!("{said}");
                            }
                            continue;
                        }
                        None => Err(io::Error::new(io::ErrorKind::InvalidData, error)),
                    },
                },
                Ok(None) => return,
                Err(error) => Err(error),
            };
            if greeted.is_none() {
                greeted = Some(match &frame {
                    Ok(Frame::Hello(hello)) if store::folders::safe(&hello.machine).is_ok() => {
                        hello.machine.clone()
                    }
                    _ => "the other end".to_owned(),
                });
            }
            let failed = frame.is_err();
            if let Ok(frame) = &frame {
                came.fetch_add(1, Ordering::Relaxed);
                // Its asker's wait runs from here, not from when
                // the link's own work reaches it.
                starts_read.read(frame);
            }
            if sender.send(frame).is_err() || failed {
                return;
            }
        }
    });
    (frames, Reader(task, starts))
}

/// Writes `frame` as a line, ending the link when the other end takes none
/// of it for [`SILENT_AFTER`]. A write that never goes through would hold
/// the link past every keep that judges silence: a cloud machine's end of
/// a link went on holding its claim on a node restarted at 18:48 on 25
/// November, so the node's new link was refused there for minutes.
/// Each line written is counted by its frame's kind, and by whose it was
/// and which quest's ([`tally`]). A frame the far end is never said,
/// the machine that keeps copies being said few kinds
/// ([`Counted::holds_back`]), is neither written nor counted.
///
/// [`tally`]: crate::link::tally
pub(in crate::link) async fn send(
    writing: &mut Counted<impl AsyncWrite + Unpin>,
    frame: &Frame,
) -> io::Result<()> {
    if writing.holds_back(frame) {
        return Ok(());
    }
    let mut line = serde_json::to_vec(frame).map_err(io::Error::other)?;
    line.push(b'\n');
    let written = async {
        writing.writing.write_all(&line).await?;
        writing.writing.flush().await
    };
    tokio::time::timeout(SILENT_AFTER, written)
        .await
        .unwrap_or_else(|_| {
            Err(io::Error::new(
                io::ErrorKind::TimedOut,
                format!("the other end took nothing for {SILENT_AFTER:?}"),
            ))
        })?;
    writing.count(frame, line.len());
    Ok(())
}
