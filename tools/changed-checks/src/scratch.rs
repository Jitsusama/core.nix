//! What the crate's cases share: a folder of one test's own, gone once
//! the test ends, a wait for what another thread or program does,
//! paced to the host (`a_while`, `within`, `soon`), and git run in a
//! repository of a case's own (`git_in`).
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

/// What a case's git is run with: no user's or system's config, and a
/// name to commit by.
const ALONE: [(&str, &str); 6] = [
    ("GIT_CONFIG_GLOBAL", "/dev/null"),
    ("GIT_CONFIG_NOSYSTEM", "1"),
    ("GIT_AUTHOR_NAME", "t"),
    ("GIT_AUTHOR_EMAIL", "t@t"),
    ("GIT_COMMITTER_NAME", "t"),
    ("GIT_COMMITTER_EMAIL", "t@t"),
];

/// Runs git in `repo` with no user's or system's config, so a case reads
/// the same wherever it runs, and gives what it printed.
pub fn git_in(repo: &Path, arguments: &[&str]) -> String {
    let ran = std::process::Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(arguments)
        .envs(ALONE)
        // Run under a hook, git names its own repository in these, and
        // the cases would make their commits there.
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .output()
        .expect("git ran");
    assert!(ran.status.success(), "git {arguments:?}: {ran:?}");
    String::from_utf8_lossy(&ran.stdout).trim().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn what_never_comes_is_waited_for_to_the_limit_in_five_asks_at_most() {
        let asks = Cell::new(0);
        let began = Instant::now();
        let came = within(Duration::from_millis(20), || {
            asks.set(asks.get() + 1);
            false
        });
        // A sleep lasts at least what it is asked, so the fifth ask
        // comes twenty milliseconds in or later, on any host: more
        // asks mean the wait went past its limit, or didn't sleep.
        // No fewest is held: a thread kept off the processor for the
        // whole limit is rightly asked once. Nor is the time waited,
        // which load stretches: a wait that sleeps too long between
        // its asks passes here.
        assert!(
            !came && asks.get() <= 5 && began.elapsed() >= Duration::from_millis(20),
            "what never came was said to have, was given up early, or was asked for \
             more often than its limit leaves time for: asked {} times",
            asks.get()
        );
    }

    #[test]
    fn what_comes_at_the_third_ask_is_seen_then() {
        // True from the third ask on, so a wait that passed over it
        // fails at the fourth, not at the limit.
        let asks = Cell::new(0);
        let came = within(a_while(), || {
            asks.set(asks.get() + 1);
            asks.get() >= 3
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
