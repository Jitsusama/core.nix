//! The cases of a pass whose run built no library: main's copy of
//! the gate lets a head that moves nothing compiled off the
//! library's tests and says so in a line of its log, which stands in
//! the build's place where checks are left to the gate and the line
//! names the head asked of.

use std::fs;

use super::tests::{folder, left, line};
use super::*;

/// A head's whole name, as `ready` is asked of it.
const HEAD: &str = "5b0c7e1d9a3f4826d0b1c2e3f4a5968778695a4b";

/// The line main's copy of the gate writes of a head it let off,
/// as far as that head's name.
const LINE: &str = "left to the landed run: the library's tests, the command's and the doc \
                    tests, neither built nor run at 5b0c7e1d9a3f: the main that holds\n";

/// What a pass that let its head off is told besides.
const TOLD: &str = "; that run built no library, since the head moves nothing compiled under \
                    the crate's folder, so the checks changed-checks left to it first run on \
                    the main that holds the merge, where a red is one revert by the head's \
                    writer";

#[test]
fn a_pass_that_let_its_head_off_the_library_stands_where_checks_are_left_to_it() {
    let folder = folder("let-off");
    let log = left(
        "rc=0",
        &format!(
            "{}program 0f\nred-first-rc=0 seconds=3 ended 02:52:52\n{LINE}",
            line(HEAD, "none")
        ),
    )
    .log
    .expect("the case keeps a log");
    fs::write(folder.join("gate-5b0c7e1d.log"), log).expect("the log wasn't written");
    assert_eq!(
        built_whole(HEAD, "the writers' gate passed".to_owned(), &folder, true),
        Ok(Some(format!("the writers' gate passed{TOLD}"))),
        "a pass that let its head off the library wasn't told as one that built none"
    );
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn the_line_of_a_head_let_off_holds_nothing_in_a_log_that_names_no_copy_of_the_gate() {
    let unnamed =
        library(LINE, HEAD).expect_err("a log that names no copy of the gate let a head off");
    assert!(
        unnamed.contains("its log doesn't say which copy of the gate ran"),
        "a head let off by a copy unnamed wasn't refused in words that say so: {unnamed}"
    );
}

#[test]
fn a_run_that_built_the_library_is_told_as_one_whatever_else_its_log_says() {
    let both = format!("program 0f\nlib-build-rc=0 seconds=430 ended 15:46:30\n{LINE}");
    assert_eq!(
        library(&both, HEAD),
        Ok("; that run built the library, which the checks changed-checks left to it stand on"),
        "a run that built the library was told as one that built none"
    );
}

#[test]
fn words_that_only_hold_the_line_of_a_head_let_off_let_none_off() {
    let within = format!("program 0f\ncargo said: {LINE}");
    let unbuilt =
        library(&within, HEAD).expect_err("a line that only holds the words let a head off");
    assert!(
        unbuilt.contains("its log holds no line opening «lib-build-rc=0»"),
        "a log whose line only holds the words wasn't refused as one that built nothing: \
         {unbuilt}"
    );
}

#[test]
fn the_line_of_another_head_let_off_lets_this_head_off_nothing() {
    let other = "5b0c7e1d9a3e4826d0b1c2e3f4a5968778695a4b";
    let theirs = library(&format!("program 0f\n{LINE}"), other)
        .expect_err("a line that names another head let this one off");
    assert_eq!(
        theirs,
        "its log's line opening «left to the landed run:» names 5b0c7e1d9a3f as the head let \
         off the library's tests, and this head is 5b0c7e1d9a3e, so nothing says that run \
         let this head off, and changed-checks leaves to it the checks \
         tools/merge-net/left-to-the-gate.txt names",
        "a head let off by another head's line wasn't refused in words that name both"
    );
}

#[test]
fn the_line_of_a_head_let_off_holds_to_the_twelve_the_gate_writes_and_no_fewer() {
    for (line, names) in [
        (
            "left to the landed run: the tests, neither built nor run at 5b0c7e1d: ",
            "5b0c7e1d",
        ),
        (
            "left to the landed run: the tests, neither built nor run at : ",
            "no head",
        ),
        ("left to the landed run: the tests", "no head"),
    ] {
        let fewer = library(&format!("program 0f\n{line}\n"), HEAD)
            .expect_err("a line that names no twelve of the head let it off");
        assert!(
            fewer.contains(&format!("names {names} as the head let off")),
            "a line that names {names} wasn't refused in words that say so: {fewer}"
        );
    }
}
