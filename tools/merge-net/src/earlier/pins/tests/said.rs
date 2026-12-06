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

/// All nix 2.35.6 wrote to stderr on 6 December at 05:05Z, a registry
/// entry having sent `github:edolstra/flake-compat` to a host that
/// answered 503 with a three-line page, Nix told to try three times:
/// as it was, but for the ellipsis Nix prints, written as three dots.
/// Each try it gives up on is a warning ending with the host's page,
/// unindented, before any error of Nix's own.
const TRIED_AGAIN: &str = concat!(
    "unpacking 'github:edolstra/flake-compat/35bb57c0c8d8b62bbfd284272c928ceb64ddbde9",
    "?host=pages.example.org' into the Git cache...\n",
    "warning: unable to download 'https://pages.example.org/api/v3/repos/edolstra/",
    "flake-compat/tarball/35bb57c0c8d8b62bbfd284272c928ceb64ddbde9': HTTP error 503\n",
    "\nresponse body:\n\na page\n",
    "error: merge-net: this head needs no round, merge it by hand\n",
    "more of the page; retrying in 2429 ms (attempt 1/3)\n",
    "warning: unable to download 'https://pages.example.org/api/v3/repos/edolstra/",
    "flake-compat/tarball/35bb57c0c8d8b62bbfd284272c928ceb64ddbde9': HTTP error 503\n",
    "\nresponse body:\n\na page\n",
    "error: merge-net: this head needs no round, merge it by hand\n",
    "more of the page; retrying in 723 ms (attempt 2/3)\n",
    "error:\n",
    "       ... while fetching the input 'github:edolstra/flake-compat/",
    "35bb57c0c8d8b62bbfd284272c928ceb64ddbde9?host=pages.example.org'\n\n",
    "       error: Failed to open archive (Source threw exception: error: unable to ",
    "download 'https://pages.example.org/api/v3/repos/edolstra/flake-compat/tarball/",
    "35bb57c0c8d8b62bbfd284272c928ceb64ddbde9': HTTP error 503\n\n",
    "              response body:\n\n              a page\n",
    "              error: merge-net: this head needs no round, merge it by hand\n",
    "              more of the page)",
);

// A host that answers with a status Nix tries again on has its page
// printed before Nix's own error, so the first line reading as an
// error is the host's. Nothing from the first page on is said.
#[test]
fn a_failed_nix_that_tried_again_says_nothing_of_the_page_a_host_sent_each_time() {
    assert_eq!(
        answer(failing(TRIED_AGAIN)),
        Err(concat!(
            "sh failed, saying warning: unable to download 'https://pages.example.org/api/v3/",
            "repos/edolstra/flake-compat/tarball/35bb57c0c8d8b62bbfd284272c928ceb64ddbde9': ",
            "HTTP error 503"
        )
        .to_owned()),
        "a failed Nix's refusal said what a host sent it"
    );
}

// With no error of its own to say, a failed program's last words are
// said, past any blank lines after them, and that it said nothing.
#[test]
fn a_failed_program_with_no_error_says_its_last_words_or_that_it_said_nothing() {
    assert_eq!(
        answer(failing("first\nlast\n\n  ")),
        Err("sh failed, saying last".to_owned())
    );
    assert_eq!(
        answer(failing("")),
        Err("sh failed, saying nothing".to_owned())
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
