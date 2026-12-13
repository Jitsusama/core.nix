//! The files a process holds open are read by what the kernel says of
//! them, and none is looked at but the one the node means.
//!
//! A look at a file asks the mount it lies under, and a mount that has
//! stopped answering holds whoever asks it for as long as it is
//! silent. No stand-in makes a look wait so, which is why these are
//! held in the source.

use super::{before_its_tests, src, uncommented};

/// The lines that run of the function `opening` begins in `file`, as
/// far as the first line after it that closes at the margin.
fn runs(file: &str, opening: &str) -> String {
    let text = std::fs::read_to_string(src().join(file)).expect("a source");
    let code = uncommented(&before_its_tests(&text));
    let from = code
        .find(opening)
        .unwrap_or_else(|| panic!("{file} holds {opening} no more: name here what reads so now"));
    let body = &code[from..];
    body[..body.find("\n}\n").expect("the function ends")].to_owned()
}

// The node proved a session's owner by resolving every file the
// owner's process held open, so one file held open under a silent
// mount, a log or any other, stilled the node's look at every
// session's fence. Each entry of the folder is read as a name, once,
// in the one place that reads them, and the one look left is at a
// name already shaped as the session's log, which lies under the
// logs' own folder.
#[test]
fn the_files_a_process_holds_open_are_read_by_name_and_only_a_logs_name_is_looked_at() {
    let names = runs("node/asker/one.rs", "\npub(super) fn names_held(");
    assert!(
        names.contains("fs::read_link(file.path())"),
        "each open file is read as the name the kernel gives it"
    );
    assert_eq!(
        names.matches("file.path()").count(),
        1,
        "and is asked nothing else, so no open file's mount is waited on"
    );
    let body = runs("node/asker.rs", "\nfn holds_log(");
    assert!(
        body.contains("one::names_held(procs, pid).any(held)"),
        "the proof reads what a process holds as those names and no other way"
    );
    assert!(
        body.contains("is_log(&log, logs, &named) && lies(&log)"),
        "the one look, whether a file lies at the name, is at a name shaped as the log"
    );
}

// A link's end is told by the lock it holds on its machine's claim.
// The node looked at every file that process held open and only then
// read what the kernel says of the opening, so there too one file
// under a silent mount kept it waiting. The kernel's word of an
// opening asks no mount and says the lock and the file's number, so
// it is read first, and a file is looked at only where that word
// says it is locked whole and numbered as the claim is. Two mounts
// number their files apart, so such a file could still lie under a
// silent one: the name the kernel gives the opening asks no mount
// either, and only a file named as the claim is is looked at.
#[test]
fn a_file_a_links_end_holds_open_is_looked_at_only_once_the_kernel_says_it_is_locked() {
    let body = runs("node/nowhere/claimed.rs", "\npub(super) fn holds(");
    let body = body.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        body.contains(r#"fs::read_to_string(process.join("fdinfo")"#),
        "what the kernel says of each opening is read"
    );
    assert!(
        body.contains(".is_ok_and(locked) && fs::read_link(entry.path()).is_ok_and(named)"),
        "and the name of the opening only after it, where it says the lock"
    );
    assert!(
        body.contains(".is_ok_and(named) && fs::metadata(entry.path())"),
        "and a file is looked at only after both, where it is named as the claim is"
    );
}
