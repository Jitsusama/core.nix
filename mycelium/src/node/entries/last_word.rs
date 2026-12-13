//! A reader's own words of why it ended: the last line it wrote on
//! its error stream, which the node says a reader that ended badly
//! failed with, to its asker and in its log.

use tokio::io::AsyncReadExt;

/// The most bytes of what a reader wrote last on its error stream
/// that the node keeps, to say why it ended badly ([`last_word`]).
const WHY_MOST: usize = 256;

/// Reads what a reader `wrote` on its error stream to that
/// stream's end, as it comes, so a reader that writes there never
/// waits on the node, and keeps the last [`WHY_MOST`] bytes. Answers
/// the last line among them that holds anything, as the words a
/// failure ends with: the reader's own of why it ended, which
/// until the change after 12 December 2026 the node never read.
pub(super) async fn last_word(wrote: Option<tokio::process::ChildStderr>) -> Option<String> {
    let (mut wrote, mut kept, mut piece) = (wrote?, Vec::new(), [0; 1024]);
    while let Ok(read @ 1..) = wrote.read(&mut piece).await {
        kept.extend_from_slice(&piece[..read]);
        kept.drain(..kept.len().saturating_sub(WHY_MOST));
    }
    let kept = String::from_utf8_lossy(&kept);
    let mut lines = kept.lines().rev().map(str::trim);
    (lines.find(|line| !line.is_empty())).map(|last| format!(": {last}"))
}
