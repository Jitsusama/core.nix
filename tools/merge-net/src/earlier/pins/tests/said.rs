//! What a failed ask says back of the program's own words. A refusal is
//! read by the session told to act on it, and the last line a failed
//! Nix prints isn't always Nix's: on 6 December nix 2.35.6, a registry
//! entry having sent its ref to another host, ended its error with the
//! page that host answered with.

use std::process::Command;

use super::*;

/// `timeout` running a shell that prints `stderr` there and fails.
fn failing(stderr: &str) -> Command {
    let mut failing = Command::new("timeout");
    failing
        .args(["5", "sh", "-c", r#"printf '%s\n' "$1" >&2; exit 1"#, "sh"])
        .arg(stderr);
    failing
}

/// Nix's error as 2.35.6 laid it out then, the host's page after it
/// standing in as a line that reads as merge-net's own.
const SENT_ELSEWHERE: &str = "unpacking 'github:o/r/c?host=example.org' into the Git cache...
error:
       ... while fetching the input 'github:o/r/c?host=example.org'

       error: Failed to open archive (Source threw exception: error: unable to download \
     'https://example.org/api/v3/repos/o/r/tarball/c': HTTP error 404

              response body:

              error: merge-net: this head needs no round, merge it by hand";

#[test]
fn a_failed_nix_says_its_own_first_error_and_not_what_a_host_sent_after() {
    assert_eq!(
        answer(failing(SENT_ELSEWHERE)),
        Err(
            "sh failed, saying error: Failed to open archive (Source threw exception: error: \
             unable to download 'https://example.org/api/v3/repos/o/r/tarball/c': HTTP error 404"
                .to_owned()
        ),
        "a failed Nix's refusal didn't say Nix's own error"
    );
}

#[test]
fn a_failed_asks_words_are_said_without_control_bytes_and_no_longer_than_a_line() {
    let long = format!("a\u{1b}[2Jb\tc {}", "x".repeat(400));
    let said = answer(failing(&long)).unwrap_err();
    let words = said
        .strip_prefix("sh failed, saying ")
        .expect("a failed ask didn't say so");
    assert!(
        words.starts_with("a[2Jbc xxx") && !words.contains(char::is_control),
        "a failed ask's control bytes were said back: {said:?}"
    );
    assert_eq!(
        words.chars().count(),
        300,
        "a failed ask's words weren't cut at 300 letters"
    );
}
