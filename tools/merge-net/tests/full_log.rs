//! The train says what it does in its log, `train/train.log`, which its
//! unit gives it as its output and as where its errors go. A full disk
//! under the net's state refuses each word there, and a word printed
//! rather than written ends the ride where it stands, before the rider
//! it was about left the train.
#![cfg(target_os = "linux")]

use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};

/// A file that takes no word, as a log on a full disk does.
fn full() -> File {
    OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("/dev/full opens")
}

/// A state folder of this test's own, named by `name`, with nothing in it.
fn state(name: &str) -> PathBuf {
    let state =
        std::env::temp_dir().join(format!("merge-net-full-log-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&state);
    fs::create_dir_all(state.join("train")).expect("the train's folder is made");
    state
}

/// How a ride over `state` from the repository at `url` ends when neither
/// its output nor its errors take a word, as its unit gives it both.
fn ride(state: &Path, url: &str) -> ExitStatus {
    let ended = Command::new(env!("CARGO_BIN_EXE_merge-net"))
        .arg("ride")
        .current_dir(state)
        .env("NO_COLOR", "1")
        .env("MERGE_NET_STATE", state)
        .env("MERGE_NET_REPOSITORY", url)
        .stdin(Stdio::null())
        .stdout(full())
        .stderr(full())
        .status()
        .expect("merge-net ran");
    let _ = fs::remove_dir_all(state);
    ended
}

#[test]
fn a_ride_whose_log_takes_no_word_ends_as_one_whose_log_does() {
    let state = state("no-rider");
    // A checkout already made, so the ride clones nothing, and no rider:
    // it says no one waits and ends.
    fs::create_dir_all(state.join("train/checkout/.git")).expect("the checkout's folder is made");
    let ended = ride(&state, "https://github.com/Jitsusama/core.nix");
    assert_eq!(
        ended.code(),
        Some(0),
        "a ride that couldn't write its log ended {ended:?}"
    );
}

// The round on #8084, F3, F8, F17 and F20: the train's own modules wrote
// their words, and the ride still reached a printed one outside them, the
// reason it ends for, on the same full log.
#[test]
fn a_ride_that_fails_on_a_full_log_ends_as_failed_rather_than_panics() {
    let state = state("no-repository");
    // No checkout, and a repository that isn't there to clone one from,
    // so the ride ends with its reason, which the log can't take.
    let nowhere = state.join("no-repository-here");
    let ended = ride(&state, &nowhere.display().to_string());
    assert_eq!(
        ended.code(),
        Some(1),
        "a ride that failed and couldn't say why ended {ended:?}, where a panic ends 101"
    );
}
