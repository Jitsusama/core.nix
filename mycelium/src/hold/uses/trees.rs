//! What a session's work trees hold on its machine's disk, as the
//! machine's disk guard last counted them. Nothing reads it yet:
//! this holds where a test has its thread look for a guard's
//! counts, and how far ahead it has that thread read the clock.

#[cfg(test)]
use std::path::PathBuf;
#[cfg(test)]
use std::time::Duration;

#[cfg(test)]
thread_local! {
    /// Where a test has this thread look for a guard's counts.
    static LOOKS_AT: std::cell::RefCell<Option<PathBuf>> =
        const { std::cell::RefCell::new(None) };
    /// How far ahead a test has this thread read the clock.
    static AHEAD: std::cell::Cell<Duration> = const { std::cell::Cell::new(Duration::ZERO) };
}

/// Has every laying on this thread look for the guard's counts in
/// the file `kept`, for as long as what it answers is kept.
#[cfg(test)]
#[must_use = "the thread looks there only while this is kept"]
pub(crate) fn look_at(kept: PathBuf) -> Looking {
    LOOKS_AT.set(Some(kept));
    Looking
}

/// A test's thread looking for a guard's counts where the test said
/// ([`look_at`]), until this is dropped.
#[cfg(test)]
pub(crate) struct Looking;

#[cfg(test)]
impl Drop for Looking {
    fn drop(&mut self) {
        LOOKS_AT.set(None);
    }
}

/// Has this thread read the clock `by` further ahead from now on,
/// so a test ages a reading without waiting.
#[cfg(test)]
pub(crate) fn later(by: Duration) {
    AHEAD.set(AHEAD.get() + by);
}
