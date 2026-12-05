//! A watch takes the count its environment says as it starts, says it in
//! the net's own log before it reaches git, and writes it down for
//! `merge-net status`. Each case here starts a watch over a state folder
//! of its own and a repository that can't exist, so the watch gets past
//! its count and ends at git; none reaches a builder.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// A repository nothing can make: no folder is under a device.
const NO_REPOSITORY: &str = "/dev/null/no-repository";

/// A state folder of this test's own, named by `name`, not yet made.
fn state(name: &str) -> PathBuf {
    let state = std::env::temp_dir().join(format!("merge-net-count-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&state);
    state
}

/// What merge-net says and ends with, asked `args` over `state`, with
/// `count` as the count its environment says.
fn ran(args: &[&str], state: &Path, count: &OsStr) -> Output {
    Command::new(env!("CARGO_BIN_EXE_merge-net"))
        .args(args)
        .current_dir(std::env::temp_dir())
        .env("NO_COLOR", "1")
        .env("MERGE_NET_STATE", state)
        .env("MERGE_NET_AT_ONCE", count)
        .env("MERGE_NET_REPOSITORY", NO_REPOSITORY)
        .stdin(Stdio::null())
        .output()
        .expect("merge-net ran")
}

fn said(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// Watch once over a fresh state with `count` said, and give the lines of
/// the net's log and what `merge-net status` says after. The watch must
/// have gone on to the repository: a watch stopped at its count ends 1 as
/// well, so its ending alone tells nothing.
fn watched(name: &str, count: &OsStr) -> (Vec<String>, String) {
    let state = state(name);
    let watch = ran(&["watch", "--once"], &state, count);
    let log = std::fs::read_to_string(state.join("logs/net.log")).unwrap_or_default();
    let status = ran(&["status"], &state, OsStr::new(""));
    let _ = std::fs::remove_dir_all(&state);
    let errors = said(&watch.stderr);
    assert!(
        watch.status.code() == Some(1) && errors.contains(NO_REPOSITORY),
        "at {}, the watch didn't go on to the repository: it ended {:?}, saying {errors}",
        count.display(),
        watch.status
    );
    assert_eq!(status.status.code(), Some(0), "{}", said(&status.stderr));
    (
        log.lines().map(str::to_owned).collect(),
        said(&status.stdout),
    )
}

#[test]
fn a_watch_says_the_count_it_runs_in_its_log_and_to_status() {
    // The count is said from what the net's state carries to its rounds,
    // so a count read and never carried says twelve here.
    let (log, status) = watched("six", OsStr::new("6"));
    assert!(
        log.first()
            .is_some_and(|line| line.contains("runs 6 VM tests at once")
                && line.contains("up to 40 runs at once")),
        "the log doesn't open with the count: {log:?}"
    );
    assert!(
        status.lines().any(|line| line == "at once 6"),
        "status doesn't say the count: {status}"
    );
}

#[test]
fn a_watch_whose_count_it_cant_keep_goes_on_and_says_why_first() {
    // A count the net can't keep once stopped it with a line on standard
    // error alone, each minute its unit started it again, and its own log
    // said nothing.
    for (name, count, why, runs) in [
        ("under", "2", "MERGE_NET_AT_ONCE is 2, under the 3", 3),
        ("over", "120", "MERGE_NET_AT_ONCE is 120, over the 24", 24),
        (
            "word",
            "six",
            "MERGE_NET_AT_ONCE is \"six\", which is no count",
            3,
        ),
        ("blank", " ", "MERGE_NET_AT_ONCE is set to nothing", 12),
    ] {
        let (log, status) = watched(name, OsStr::new(count));
        assert!(
            log.first().is_some_and(
                |line| line.contains(why) && line.contains(&format!("so the net runs {runs}:"))
            ),
            "at {count:?}, the log doesn't open with what was wrong: {log:?}"
        );
        assert!(
            log.get(1)
                .is_some_and(|line| line.contains(&format!("runs {runs} VM tests at once"))),
            "at {count:?}, the log doesn't then say the count: {log:?}"
        );
        assert!(
            status
                .lines()
                .any(|line| line.starts_with(&format!("at once {runs}, as {why}"))),
            "at {count:?}, status doesn't say the count and what was wrong: {status}"
        );
    }
}

#[cfg(unix)]
#[test]
fn a_count_that_isnt_text_runs_three_and_is_said_escaped() {
    use std::os::unix::ffi::OsStrExt;
    let (log, _) = watched("bytes", OsStr::from_bytes(b"\x1b\xff"));
    assert!(
        log.first()
            .is_some_and(|line| line.contains("which is no count")
                && line.contains("so the net runs 3:")
                && !line.contains('\x1b')),
        "the log doesn't open with the bytes escaped: {log:?}"
    );
}
