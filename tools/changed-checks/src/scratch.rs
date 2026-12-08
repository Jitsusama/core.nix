//! A folder of one test's own, gone once the test ends.
//!
//! The tests run with `$TMPDIR` set to a quest's scratch, which stays until
//! the quest ends, so a folder a test left behind stayed for weeks: on 7
//! November 2,137 of them sat in quests' scratch, each one more for any walk
//! through it to open. Removing the folder on drop removes it even when the
//! test fails.

use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// How long a busy host is allowed for what takes an idle one a
/// moment: a thread or a process to start and do one thing, or one
/// killed to be gone. Ten seconds, stretched by the host's pace: a
/// fixed second failed the keeps' case twice on 8 December, and a
/// fixed minute would hold a broken case, and each mutant a case
/// catches, a minute. A case waits it out only where it fails.
pub fn a_while() -> Duration {
    test_pace::Timed::start().allowed(Duration::from_secs(10))
}

/// Whether `came` within `limit`, asked every five milliseconds, and
/// once more after the limit has passed: a thread kept from running
/// past the limit still sees what came meanwhile.
pub fn within(limit: Duration, came: impl Fn() -> bool) -> bool {
    let began = Instant::now();
    loop {
        if came() {
            return true;
        }
        if began.elapsed() >= limit {
            return false;
        }
        // Polls: what a case waits for has no event to wait on.
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Whether `came` within a while.
pub fn soon(came: impl Fn() -> bool) -> bool {
    within(a_while(), came)
}

pub struct Scratch(PathBuf);

impl Scratch {
    /// An empty folder named for this run and the test, not yet made.
    pub fn new(test: &str) -> Self {
        let folder =
            std::env::temp_dir().join(format!("changed-checks-{}-{test}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        Self(folder)
    }
}

impl Deref for Scratch {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for Scratch {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn what_never_comes_is_waited_for_to_the_limit_and_no_longer() {
        let asks = Cell::new(0);
        let began = Instant::now();
        let came = within(Duration::from_millis(20), || {
            asks.set(asks.get() + 1);
            false
        });
        assert!(
            !came && asks.get() > 1 && began.elapsed() >= Duration::from_millis(20),
            "what never came was said to have, was asked for once, or was given up early: \
             asked {} times",
            asks.get()
        );
    }

    #[test]
    fn what_comes_at_the_third_ask_is_seen_then() {
        let asks = Cell::new(0);
        let came = within(Duration::from_secs(600), || {
            asks.set(asks.get() + 1);
            asks.get() == 3
        });
        assert_eq!(
            (came, asks.get()),
            (true, 3),
            "what came at the third ask wasn't seen, or was asked for again"
        );
    }

    #[test]
    fn what_has_come_is_seen_however_short_the_limit() {
        assert!(
            within(Duration::ZERO, || true),
            "a limit already passed gave up what had come without asking"
        );
        let asks = Cell::new(0);
        let came = within(Duration::ZERO, || {
            asks.set(asks.get() + 1);
            false
        });
        assert_eq!(
            (came, asks.get()),
            (false, 1),
            "a limit already passed was waited past, or what never came was said to have"
        );
    }

    #[test]
    fn a_scratch_folder_goes_when_its_test_ends() {
        let scratch = Scratch::new("goes");
        std::fs::create_dir_all(scratch.join("deep/er")).expect("made");
        let made = scratch.to_path_buf();
        drop(scratch);
        assert!(
            !made.exists(),
            "{} was left when its test ended",
            made.display()
        );
    }

    #[test]
    fn a_scratch_folder_goes_when_its_test_fails() {
        let made = Scratch::new("fails").to_path_buf();
        let failed = std::panic::catch_unwind(|| {
            let scratch = Scratch::new("fails");
            std::fs::create_dir_all(scratch.join("deep")).expect("made");
            panic!("the test failed");
        });
        assert!(failed.is_err(), "the failing test didn't fail");
        assert!(
            !made.exists(),
            "{} was left when its test failed",
            made.display()
        );
    }
}
