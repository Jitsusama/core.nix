//! Whether a `needs` that was asked still speaks for a change when
//! `ready` is asked of it, now main's rules for which VM tests run may
//! have moved: `must-run.txt`, built into the program that answered, and
//! `lock-after.txt`, read from the change's merge base.
//!
//! Each `needs` line names the list its program was built with, as git
//! names the file's text, so the answer is held against the list it came
//! from rather than against the one the head's base holds
//! (`rules::agree`). The base's list is held to main's as well, for what
//! it says of the tests the head holds: an area that arrives with a VM
//! test of its own names a test a head from before it can't run, and a
//! `needs` there, whatever list it was built with, names only tests that
//! moved between the head and its base. A line from a build before lines named one is held
//! as it was then: by whether the head's base holds main's newest change
//! to the rules.

use std::io::Write;
use std::process::{Command, Stdio};

use crate::rules::{self, agree, lock};

/// The list a `needs` line says it answered from.
#[derive(Debug, PartialEq, Eq)]
pub enum List {
    /// Its line names none: a build from before lines did kept it.
    Unnamed,
    /// Its line names one git doesn't hold here, so nothing can be said
    /// of what it knew.
    Unread,
    /// The list, as git holds it.
    Text(String),
}

/// Whether a `needs` that answered from `list` speaks for a change
/// touching `files`, with main's list `mains`, or nothing when it can't
/// be read. An unnamed list speaks when `base_holds`, the old rule. A
/// named one speaks when main's names nothing more for the files than it
/// does, nor than `based`, the list at the head's merge base, does, and,
/// for a change moving the lock, when `lock_same`: the list of inputs a
/// lock may move alone is at its merge base as main holds it.
pub fn speaks(
    mains: Option<&str>,
    files: &[String],
    list: &List,
    base_holds: impl FnOnce() -> bool,
    based: impl FnOnce() -> Option<String>,
    lock_same: impl FnOnce() -> bool,
) -> bool {
    match (list, mains) {
        (List::Unnamed, _) => base_holds(),
        (List::Text(heard), Some(mains)) => {
            agree::names_no_more(mains, heard, files)
                && based().is_some_and(|base| agree::names_no_more(mains, &base, files))
                && (!files.iter().any(|file| file == lock::LOCK) || lock_same())
        }
        (List::Unread, _) | (List::Text(_), None) => false,
    }
}

/// The name git gives the list this program was built with, which each
/// `needs` line keeps, or nothing when git can't say.
pub fn answered_from() -> Option<String> {
    let mut git = Command::new("git")
        .args(["hash-object", "--stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    // The list is a few thousand bytes, less than a pipe holds, so git
    // reading it all before it prints can't stall this write.
    git.stdin
        .take()?
        .write_all(rules::built_in().as_bytes())
        .ok()?;
    let said = git.wait_with_output().ok()?;
    said.status
        .success()
        .then(|| String::from_utf8_lossy(&said.stdout).trim().to_owned())
        .filter(|name| is_a_name(name))
}

/// Whether `name` reads as git's name for a file's text, so a line's
/// word is never handed to git as anything else.
fn is_a_name(name: &str) -> bool {
    matches!(name.len(), 40 | 64) && name.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// What each `needs` line is held against for a change touching `files`
/// with main at `main`.
pub struct Judge<'a> {
    main: &'a str,
    files: &'a [String],
    mains: Option<String>,
    rules: String,
}

impl<'a> Judge<'a> {
    /// Read main's list and the newest commit to change the rules.
    pub fn at(main: &'a str, files: &'a [String]) -> Self {
        Self {
            main,
            files,
            mains: crate::git(&["cat-file", "blob", &format!("{main}:{}", rules::LIST)]).ok(),
            rules: newest_rules(main),
        }
    }

    /// Whether the line kept for a `needs` at `head`, naming `list`,
    /// speaks for the change.
    pub fn speaks(&self, head: &str, list: Option<&str>) -> bool {
        let list = match list {
            None => List::Unnamed,
            Some(name) if is_a_name(name) => {
                crate::git(&["cat-file", "blob", name]).map_or(List::Unread, List::Text)
            }
            Some(_) => List::Unread,
        };
        speaks(
            self.mains.as_deref(),
            self.files,
            &list,
            || self.rules.is_empty() || holds(&self.rules, head),
            || based(head, self.main),
            || lock_same(head, self.main),
        )
    }
}

/// Whether `newer` holds `older`.
fn holds(older: &str, newer: &str) -> bool {
    Command::new("git")
        .args(["merge-base", "--is-ancestor", older, newer])
        .status()
        .is_ok_and(|status| status.success())
}

/// The list at the merge base of `head` and `main`, or nothing when git
/// can't say.
fn based(head: &str, main: &str) -> Option<String> {
    let base = crate::git(&["merge-base", head, main]).ok()?;
    crate::git(&["cat-file", "blob", &format!("{base}:{}", rules::LIST)]).ok()
}

/// Whether `lock-after.txt` at the merge base of `head` and `main`, where
/// `needs` read it, is as `main` holds it; a list neither holds is the
/// same, and lets nothing through.
fn lock_same(head: &str, main: &str) -> bool {
    let Ok(base) = crate::git(&["merge-base", head, main]) else {
        return false;
    };
    let named = |commit: &str| {
        crate::git(&[
            "rev-parse",
            "--verify",
            "--quiet",
            &format!("{commit}:{}", lock::LOCK_AFTER),
        ])
        .ok()
    };
    named(&base) == named(main)
}

/// The newest commit on `main` to change the rules for which VM tests run
/// before a merge, the inputs a lock may move alone among them, or nothing
/// when git can't say.
fn newest_rules(main: &str) -> String {
    crate::git(&[
        "log",
        "-1",
        "--format=%H",
        main,
        "--",
        rules::LIST,
        lock::LOCK_AFTER,
    ])
    .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEARD: &str = "boot: modules/boot/* => vm-boot-*\n";
    const MAINS: &str = "boot: modules/boot/* => vm-boot-*\n\
                         desktop pace: modules/quickshell/* => vm-desktop-keeps-pace\n";

    fn files(names: &[&str]) -> Vec<String> {
        names.iter().map(|&name| name.to_owned()).collect()
    }

    fn never() -> bool {
        panic!("asked what this list's answer doesn't turn on")
    }

    fn no_base() -> Option<String> {
        panic!("asked for the base's list, which this answer doesn't turn on")
    }

    fn base(list: &str) -> impl FnOnce() -> Option<String> {
        let list = list.to_owned();
        move || Some(list)
    }

    #[test]
    fn an_answer_from_an_older_list_speaks_where_mains_names_no_more() {
        // 4 December: #8098 touched a sweep script, #8095 then added the
        // shell's area, and #8098 was made to take main in and gate again.
        let heard = List::Text(HEARD.to_owned());
        let sweep = files(&["modules/pi/timers/sweep-room.sh"]);
        assert!(
            speaks(Some(MAINS), &sweep, &heard, never, base(HEARD), never),
            "a change the new area doesn't name had to be asked again"
        );
        let shell = files(&["modules/quickshell/Launcher.qml"]);
        assert!(
            !speaks(Some(MAINS), &shell, &heard, never, no_base, never),
            "a build without the shell's area spoke for a shell change"
        );
        // The same build asked on a base that holds main's list answers
        // from the list it was built with all the same.
        assert!(
            !speaks(Some(MAINS), &shell, &heard, || true, no_base, never),
            "a stale build spoke because its head's base held the new list"
        );
    }

    #[test]
    fn an_answer_from_mains_list_doesnt_speak_where_the_base_lacks_the_area() {
        // An area that lands with a VM test of its own: a head from
        // before it holds no such test, so a `needs` there names none,
        // though the build asked holds main's list.
        let heard = List::Text(MAINS.to_owned());
        let shell = files(&["modules/quickshell/Launcher.qml"]);
        assert!(
            !speaks(Some(MAINS), &shell, &heard, never, base(HEARD), never),
            "a head from before the shell's area merged on a needs that couldn't name its test"
        );
        assert!(
            speaks(Some(MAINS), &shell, &heard, never, base(MAINS), never),
            "a head whose base holds the shell's area had to be asked again"
        );
        assert!(
            !speaks(Some(MAINS), &shell, &heard, never, || None, never),
            "a base whose list git can't read was taken as holding main's"
        );
    }

    #[test]
    fn a_lock_change_is_held_to_the_inputs_main_lets_move_alone() {
        let heard = List::Text(MAINS.to_owned());
        let lock = files(&[lock::LOCK]);
        assert!(
            speaks(Some(MAINS), &lock, &heard, never, base(MAINS), || true),
            "a lock judged by the list main holds had to be asked again"
        );
        assert!(
            !speaks(Some(MAINS), &lock, &heard, never, base(MAINS), || false),
            "a lock judged by another list of inputs than main's spoke"
        );
    }

    #[test]
    fn a_line_naming_no_list_is_held_by_its_base_as_before() {
        let sweep = files(&["modules/pi/timers/sweep-room.sh"]);
        assert!(speaks(
            Some(MAINS),
            &sweep,
            &List::Unnamed,
            || true,
            no_base,
            never
        ));
        assert!(!speaks(
            Some(MAINS),
            &sweep,
            &List::Unnamed,
            || false,
            no_base,
            never
        ));
    }

    #[test]
    fn a_list_that_cant_be_read_speaks_for_nothing() {
        let sweep = files(&["modules/pi/timers/sweep-room.sh"]);
        assert!(
            !speaks(Some(MAINS), &sweep, &List::Unread, never, no_base, never),
            "a list git doesn't hold was taken as knowing main's"
        );
        assert!(
            !speaks(
                None,
                &sweep,
                &List::Text(MAINS.to_owned()),
                never,
                no_base,
                never
            ),
            "an answer spoke though main's list couldn't be read"
        );
    }

    #[test]
    fn only_gits_names_for_a_text_are_names() {
        assert!(is_a_name("0123456789abcdef0123456789abcdef01234567"));
        assert!(!is_a_name("--batch"));
        assert!(!is_a_name("0123456789abcdef"));
        assert!(!is_a_name("origin/main:tools/merge-net/must-run.txt"));
    }

    #[test]
    fn the_list_built_in_has_a_name() {
        let name = answered_from().expect("git gave the built-in list no name");
        assert!(is_a_name(&name), "{name} isn't a name git gives a text");
    }
}
