//! What holds a read of these tests until its case frees it, by no
//! clock, and gives it up aloud where half a minute frees it of
//! nothing, failing its case by name: so a measure that waits for
//! its read without end hangs no case. A case that frees its read
//! may wait until the thread that read was made on has ended, by
//! no clock either, so it finds the read ended by asking once.

use std::cell::RefCell;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::Duration;

/// How long a held read waits to be freed before it gives up: far
/// past the measure's second, which is all a case holds one for.
const GIVES_UP: Duration = Duration::from_secs(30);

thread_local! {
    /// What a thread that made a held read's wait keeps until it
    /// ends: a thread lets go of what it keeps only once all it
    /// ran is done, so the case that waits for that
    /// ([`Frees::ended`]) is told by it and asks no clock.
    static UNTIL_ENDED: RefCell<Vec<Sender<()>>> = const { RefCell::new(Vec::new()) };
}

/// What frees a held read as it is dropped. Dropped after its read
/// gave up unfreed, it fails its case by name unless that case is
/// failing already: a read that gives up ends, which a measure may
/// take for a read that ended with no answer, and no case is to
/// pass or fail by that.
pub(in crate::facts::tests) struct Frees {
    free: Option<Sender<()>>,
    ended: Receiver<()>,
    gave_up: Arc<AtomicBool>,
}

impl Frees {
    /// Frees its read, which has begun, and waits until the thread
    /// that read was made on has ended: so all that thread was to
    /// do with the read's answer is done, and a measure asked next
    /// finds the read ended. One whose thread hasn't ended within
    /// [`GIVES_UP`] fails its case here.
    pub(in crate::facts::tests) fn ended(mut self) {
        drop(self.free.take());
        assert_eq!(
            self.ended.recv_timeout(GIVES_UP),
            Err(RecvTimeoutError::Disconnected),
            "a freed read's thread ends within {} s, letting go of what it kept",
            GIVES_UP.as_secs()
        );
    }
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
    let (ends, ended) = mpsc::channel::<()>();
    let gave_up = Arc::new(AtomicBool::new(false));
    let guard = Frees {
        free: Some(free),
        ended,
        gave_up: Arc::clone(&gave_up),
    };
    let wait = move || {
        UNTIL_ENDED.with_borrow_mut(|kept| kept.push(ends));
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
