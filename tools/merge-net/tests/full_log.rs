//! The train says what it does in its log, `train/train.log`, which its
//! unit gives it as its output. A full disk under the net's state refuses
//! each word there, and a word printed rather than written ends the ride
//! where it stands, before the rider it was about left the train.
#![cfg(target_os = "linux")]

use std::fs::{self, OpenOptions};
use std::process::{Command, Stdio};

#[test]
fn a_ride_whose_log_takes_no_word_ends_as_one_whose_log_does() {
    let state = std::env::temp_dir().join(format!("merge-net-full-log-{}", std::process::id()));
    let _ = fs::remove_dir_all(&state);
    // A checkout already made, so the ride clones nothing, and no rider:
    // it says no one waits and ends.
    fs::create_dir_all(state.join("train/checkout/.git")).expect("the checkout's folder is made");
    let full = OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("/dev/full opens, as a log on a full disk does");
    let ended = Command::new(env!("CARGO_BIN_EXE_merge-net"))
        .arg("ride")
        .current_dir(&state)
        .env("NO_COLOR", "1")
        .env("MERGE_NET_STATE", &state)
        .stdin(Stdio::null())
        .stdout(full)
        .stderr(Stdio::piped())
        .output()
        .expect("merge-net ran");
    let _ = fs::remove_dir_all(&state);
    assert_eq!(
        ended.status.code(),
        Some(0),
        "a ride that couldn't write its log ended {:?}, saying {}",
        ended.status,
        String::from_utf8_lossy(&ended.stderr)
    );
}
