//! What holds a read of these tests until its case frees it, by no
//! clock, and gives it up aloud where half a minute frees it of
//! nothing, failing its case by name: so a measure that waits for
//! its read without end hangs no case.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::Duration;

/// How long a held read waits to be freed before it gives up: far
/// past the measure's second, which is all a case holds one for.
const GIVES_UP: Duration = Duration::from_secs(30);

/// What frees a held read as it is dropped. Dropped after its read
/// gave up unfreed, it fails its case by name unless that case is
/// failing already: a read that gives up ends, which a measure may
/// take for a read that ended with no answer, and no case is to
/// pass or fail by that.
pub(in crate::facts::tests) struct Frees {
    _free: Sender<()>,
    gave_up: Arc<AtomicBool>,
}

impl Drop for Frees {
    fn drop(&mut self) {
        assert!(
            !self.gave_up.load(Ordering::SeqCst) || std::thread::panicking(),
            "a held read gave up unfreed, so its measure waited for it past the measure's second"
        );
    }
}

/// What frees a held read, and the wait that read makes until it
/// is freed: it ends once the first is dropped, as a case does
/// when it ends and as it fails. A wait that isn't freed within
/// [`GIVES_UP`] gives up aloud, and what frees it says so as it is
/// dropped.
pub(in crate::facts::tests) fn until_freed() -> (Frees, impl FnOnce() + Send + 'static) {
    let (free, freed) = mpsc::channel::<()>();
    let gave_up = Arc::new(AtomicBool::new(false));
    let guard = Frees {
        _free: free,
        gave_up: Arc::clone(&gave_up),
    };
    let wait = move || {
        // Nothing is sent: it is freed as what frees it is dropped.
        let unfreed = freed.recv_timeout(GIVES_UP) == Err(RecvTimeoutError::Timeout);
        gave_up.store(unfreed, Ordering::SeqCst);
        assert!(
            !unfreed,
            "a held read wasn't freed within {} s, so it gives up: its measure waits for it still",
            GIVES_UP.as_secs()
        );
    };
    (guard, wait)
}
