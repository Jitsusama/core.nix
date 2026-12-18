//! What a window is given once its program is over: the rest of what
//! was shown, so the program's last words reach it before it is let
//! go.

use std::sync::Arc;

use tokio::io::AsyncWriteExt;
use tokio::sync::broadcast;

/// Gives a window what was shown and it hasn't had yet, the program over,
/// so its last words reach it before it's let go. A window that fell
/// behind as the program ended is given what's left after what it missed.
pub(super) async fn showing_the_rest(
    output: &mut broadcast::Receiver<Arc<[u8]>>,
    writing: &mut (impl AsyncWriteExt + Unpin),
) {
    loop {
        match output.try_recv() {
            Ok(bytes) => {
                if writing.write_all(&bytes).await.is_err() {
                    return;
                }
            }
            Err(broadcast::error::TryRecvError::Lagged(_)) => {}
            Err(_) => return,
        }
    }
}
