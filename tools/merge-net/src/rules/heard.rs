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
//! moved between the head and its base. A line naming no list speaks for
//! nothing: until 5 December one was held as lines were before they
//! named a list, by whether the head's base held main's newest change to
//! the rules, the weaker rule, and a build that git gave no name for its
//! list wrote the same line, so the weaker rule had no end.
//!
//! An answer that doesn't speak says why (`rules::why`), since each
//! cause has its own step and only a base behind main's is ended by
//! taking main in.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::rules::why::Unheard;
use crate::rules::{self, agree, lock};

/// The list a `needs` line says it answered from.
#[derive(Debug, PartialEq, Eq)]
pub enum List {
    /// Its line names none, as a build from before lines did wrote it
    /// and as one git gave no name writes it, so nothing can be said of
    /// what it knew.
    Unnamed,
    /// Its line names one git doesn't hold here, so nothing can be said
    /// of what it knew either.
    NotHeld,
    /// The list, as git holds it.
    Text(String),
}

/// Whether a `needs` that answered from `list` speaks for a change
/// touching `files`, with main's list `mains`, or nothing when it can't
/// be read, and why when it doesn't. It speaks when main's names nothing
/// more for the files than it does, nor than `based`, the list at the
/// head's merge base, does, and, for a change moving the lock, when
/// `lock_same`: the list of inputs a lock may move alone is at its merge
/// base as main holds it. The line's own list is judged first, since
/// asking again is a shorter step than taking main in.
pub fn speaks(
    mains: Option<&str>,
    files: &[String],
    list: &List,
    based: impl FnOnce() -> Option<String>,
    lock_same: impl FnOnce() -> bool,
) -> Result<(), Unheard> {
    let heard = match list {
        List::Unnamed => return Err(Unheard::NoList),
        List::NotHeld => return Err(Unheard::ListNotHeld),
        List::Text(heard) => heard,
    };
    let mains = mains.ok_or(Unheard::MainsUnread)?;
    if !agree::names_no_more(mains, heard, files) {
        return Err(Unheard::BuildBehind);
    }
    let base = based().ok_or(Unheard::BaseUnread)?;
    if !agree::names_no_more(mains, &base, files) {
        return Err(Unheard::BaseBehind);
    }
    if files.iter().any(|file| file == lock::LOCK) && !lock_same() {
        return Err(Unheard::LockBehind);
    }
    Ok(())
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
    repo: &'a Path,
    main: &'a str,
    files: &'a [String],
    mains: Option<String>,
}

impl<'a> Judge<'a> {
    /// Read main's list.
    pub fn at(main: &'a str, files: &'a [String]) -> Self {
        Self::in_repo(Path::new("."), main, files)
    }

    /// Read main's list in the repo at `repo`.
    fn in_repo(repo: &'a Path, main: &'a str, files: &'a [String]) -> Self {
        Self {
            repo,
            main,
            files,
            mains: crate::git_at(
                repo,
                &["cat-file", "blob", &format!("{main}:{}", rules::LIST)],
            )
            .ok(),
        }
    }

    /// Whether the line kept for a `needs` at `head`, naming `list`,
    /// speaks for the change, and why when it doesn't.
    pub fn speaks(&self, head: &str, list: Option<&str>) -> Result<(), Unheard> {
        let list = match list {
            Some(name) if is_a_name(name) => crate::git_at(self.repo, &["cat-file", "blob", name])
                .map_or(List::NotHeld, List::Text),
            Some(_) | None => List::Unnamed,
        };
        speaks(
            self.mains.as_deref(),
            self.files,
            &list,
            || based(self.repo, head, self.main),
            || lock_same(self.repo, head, self.main),
        )
    }
}

/// The list at the merge base of `head` and `main` in the repo at
/// `repo`, or nothing when git can't say.
fn based(repo: &Path, head: &str, main: &str) -> Option<String> {
    let base = crate::git_at(repo, &["merge-base", head, main]).ok()?;
    crate::git_at(
        repo,
        &["cat-file", "blob", &format!("{base}:{}", rules::LIST)],
    )
    .ok()
}

/// Whether `lock-after.txt` at the merge base of `head` and `main`, where
/// `needs` read it, names the inputs `main`'s does; a list neither holds
/// is the same, and lets nothing through. The inputs are compared, as
/// must-run.txt's areas are, never the file's text: by its text, a
/// comment edited on main sent each open lock change to take main in
/// and gate again for nothing, and by its lines in their order a list
/// sorted on main would have (#8111's council, F2, F8, F16 and F22).
/// The two must name the same inputs, not one no more than the other: a
/// head judged by a list letting more through than main's now does was
/// let through by a rule main no longer holds.
fn lock_same(repo: &Path, head: &str, main: &str) -> bool {
    let Ok(base) = crate::git_at(repo, &["merge-base", head, main]) else {
        return false;
    };
    let named = |commit: &str| {
        crate::git_at(
            repo,
            &[
                "cat-file",
                "blob",
                &format!("{commit}:{}", lock::LOCK_AFTER),
            ],
        )
        .ok()
        .map(|text| {
            let mut inputs = lock::lock_after(&text);
            inputs.sort();
            inputs.dedup();
            inputs
        })
    };
    named(&base) == named(main)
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
        assert_eq!(
            speaks(Some(MAINS), &sweep, &heard, base(HEARD), never),
            Ok(()),
            "a change the new area doesn't name had to be asked again"
        );
        let shell = files(&["modules/quickshell/Launcher.qml"]);
        assert_eq!(
            speaks(Some(MAINS), &shell, &heard, no_base, never),
            Err(Unheard::BuildBehind),
            "a build without the shell's area spoke for a shell change"
        );
    }

    #[test]
    fn an_answer_from_mains_list_doesnt_speak_where_the_base_lacks_the_area() {
        // An area that lands with a VM test of its own: a head from
        // before it holds no such test, so a `needs` there names none,
        // though the build asked holds main's list.
        let heard = List::Text(MAINS.to_owned());
        let shell = files(&["modules/quickshell/Launcher.qml"]);
        assert_eq!(
            speaks(Some(MAINS), &shell, &heard, base(HEARD), never),
            Err(Unheard::BaseBehind),
            "a head from before the shell's area merged on a needs that couldn't name its test"
        );
        assert_eq!(
            speaks(Some(MAINS), &shell, &heard, base(MAINS), never),
            Ok(()),
            "a head whose base holds the shell's area had to be asked again"
        );
        assert_eq!(
            speaks(Some(MAINS), &shell, &heard, || None, never),
            Err(Unheard::BaseUnread),
            "a base whose list git can't read was taken as holding main's"
        );
    }

    #[test]
    fn a_lock_change_is_held_to_the_inputs_main_lets_move_alone() {
        let heard = List::Text(MAINS.to_owned());
        let lock = files(&[lock::LOCK]);
        assert_eq!(
            speaks(Some(MAINS), &lock, &heard, base(MAINS), || true),
            Ok(()),
            "a lock judged by the list main holds had to be asked again"
        );
        assert_eq!(
            speaks(Some(MAINS), &lock, &heard, base(MAINS), || false),
            Err(Unheard::LockBehind),
            "a lock judged by another list of inputs than main's spoke"
        );
    }

    #[test]
    fn a_list_that_cant_be_read_speaks_for_nothing() {
        let sweep = files(&["modules/pi/timers/sweep-room.sh"]);
        assert_eq!(
            [
                speaks(Some(MAINS), &sweep, &List::Unnamed, no_base, never),
                speaks(Some(MAINS), &sweep, &List::NotHeld, no_base, never),
                speaks(None, &sweep, &List::Text(MAINS.to_owned()), no_base, never),
            ],
            [
                Err(Unheard::NoList),
                Err(Unheard::ListNotHeld),
                Err(Unheard::MainsUnread),
            ],
            "a line naming no list, one naming a list git doesn't hold, main's list unread"
        );
    }

    /// A repo whose main holds `MAINS` and lets mycelium's lock move
    /// alone, on a first commit holding `HEARD` and no list of inputs,
    /// with a branch `old` cut from that first commit and a branch `new`
    /// cut from main, each a commit on. Gives the folder.
    fn repo(name: &str) -> std::path::PathBuf {
        let repo =
            std::env::temp_dir().join(format!("merge-net-heard-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&repo);
        std::fs::create_dir_all(repo.join("tools/merge-net")).unwrap();
        let git = |arguments: &[&str]| crate::tests::git_in(&repo, arguments);
        git(&["init", "-q", "-b", "main"]);
        std::fs::write(repo.join(rules::LIST), HEARD).unwrap();
        std::fs::write(repo.join("w"), "first").unwrap();
        git(&["add", "."]);
        git(&["commit", "-qm", "first"]);
        git(&["branch", "old"]);
        std::fs::write(repo.join(rules::LIST), MAINS).unwrap();
        std::fs::write(repo.join(lock::LOCK_AFTER), "mycelium\n").unwrap();
        git(&["add", "."]);
        git(&["commit", "-qm", "the shell's area"]);
        git(&["branch", "new"]);
        for branch in ["old", "new"] {
            git(&["checkout", "-q", branch]);
            crate::tests::commit(&repo, branch);
        }
        repo
    }

    #[test]
    fn a_line_is_judged_by_the_lists_git_holds() {
        // Round 1 of #8100: every test stubbed the questions put to git,
        // so reading the wrong commit's list, or none, passed them all.
        let repo = repo("judge");
        let git = |arguments: &[&str]| crate::tests::git_in(&repo, arguments);
        let name = |list: &str| git(&["rev-parse", &format!("{list}:{}", rules::LIST)]);
        let (heard, mains) = (name("old"), name("main"));
        let shell = files(&["modules/quickshell/Launcher.qml"]);
        let sweep = files(&["modules/pi/timers/sweep-room.sh"]);
        let judge = Judge::in_repo(&repo, "main", &shell);
        assert_eq!(
            judge.speaks("new", Some(&mains)),
            Ok(()),
            "main's list on a base holding it didn't speak for a shell change"
        );
        assert_eq!(
            judge.speaks("new", Some(&heard)),
            Err(Unheard::BuildBehind),
            "a list from before the shell's area spoke for a shell change"
        );
        assert_eq!(
            judge.speaks("old", Some(&mains)),
            Err(Unheard::BaseBehind),
            "a base from before the shell's area spoke for a shell change"
        );
        assert_eq!(
            judge.speaks("new", Some(&"0".repeat(40))),
            Err(Unheard::ListNotHeld),
            "a list git doesn't hold spoke"
        );
        let judge = Judge::in_repo(&repo, "main", &sweep);
        assert_eq!(
            judge.speaks("old", Some(&heard)),
            Ok(()),
            "a change the new area doesn't name had to take main in"
        );
        // Until 5 December a line naming no list was held by the weaker
        // rule lines were held by before they named one, with no end.
        assert_eq!(
            [
                judge.speaks("new", None),
                judge.speaks("new", Some("--batch"))
            ],
            [Err(Unheard::NoList), Err(Unheard::NoList)],
            "a line naming no list, and one whose word isn't a name git gives a text"
        );
        std::fs::remove_dir_all(&repo).unwrap();
    }

    #[test]
    fn a_lock_is_held_to_the_inputs_its_own_merge_base_lets_move() {
        let repo = repo("lock");
        assert!(
            lock_same(&repo, "new", "main"),
            "a lock whose base holds main's list of inputs was held off"
        );
        assert!(
            !lock_same(&repo, "old", "main"),
            "a lock whose base holds no list of inputs was taken as judged by main's"
        );
        let lock = files(&[lock::LOCK]);
        let mains = crate::tests::git_in(&repo, &["rev-parse", &format!("main:{}", rules::LIST)]);
        let judge = Judge::in_repo(&repo, "main", &lock);
        assert_eq!(
            judge.speaks("new", Some(&mains)),
            Ok(()),
            "a lock whose base holds main's lists had to be asked again"
        );
        assert_eq!(
            judge.speaks("old", Some(&mains)),
            Err(Unheard::LockBehind),
            "a lock judged by another list of inputs than main's spoke"
        );
        std::fs::remove_dir_all(&repo).unwrap();
    }

    #[test]
    fn a_locks_list_of_inputs_is_compared_by_the_inputs_it_names() {
        // #8100's council, F30 and F51: the list was compared by its
        // text, so a comment on main held off a lock it changed nothing
        // for.
        let repo = repo("lock-inputs");
        let git = |arguments: &[&str]| crate::tests::git_in(&repo, arguments);
        git(&["checkout", "-q", "main"]);
        std::fs::write(
            repo.join(lock::LOCK_AFTER),
            "# the nodes' own input\nmycelium\n",
        )
        .unwrap();
        git(&["commit", "-qam", "say what the list holds"]);
        assert!(
            lock_same(&repo, "new", "main"),
            "a comment in main's list of inputs held off a lock it names the same inputs for"
        );
        std::fs::write(repo.join(lock::LOCK_AFTER), "mycelium\nnixpkgs\n").unwrap();
        git(&["commit", "-qam", "let nixpkgs move alone"]);
        assert!(
            !lock_same(&repo, "new", "main"),
            "a lock judged by fewer inputs than main's list names was taken as judged by it"
        );
        // A branch cut here is judged by both inputs.
        git(&["branch", "two"]);
        std::fs::write(
            repo.join(lock::LOCK_AFTER),
            "nixpkgs\n# the nodes' own input\nmycelium\nnixpkgs\n",
        )
        .unwrap();
        git(&["commit", "-qam", "sort the list, and name one twice"]);
        assert!(
            lock_same(&repo, "two", "main"),
            "a list put in another order, one input named twice, held off a lock"
        );
        // F13: the direction that matters is main naming fewer, since
        // the head was then let through by a rule main no longer holds.
        std::fs::write(repo.join(lock::LOCK_AFTER), "# none moves alone\n").unwrap();
        git(&["commit", "-qam", "let no input move alone"]);
        assert!(
            !lock_same(&repo, "two", "main"),
            "a lock judged by more inputs than main's list names was taken as judged by it"
        );
        std::fs::remove_dir_all(&repo).unwrap();
    }

    #[test]
    fn only_gits_names_for_a_text_are_names() {
        let named = |name: &str| is_a_name(name);
        assert_eq!(
            [
                named("0123456789abcdef0123456789abcdef01234567"),
                named("--batch"),
                named("0123456789abcdef"),
                named("origin/main:tools/merge-net/must-run.txt"),
            ],
            [true, false, false, false],
            "forty hex digits, a flag, sixteen hex digits, a path at a commit"
        );
    }

    #[test]
    fn the_list_built_in_has_the_name_git_gives_its_file() {
        // Round 1 of #8100: a name that was only forty hex digits passed,
        // though `ready` reads the list back from git by it.
        let name = answered_from().expect("git gave the built-in list no name");
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/must-run.txt");
        let said = Command::new("git")
            .args(["hash-object", "--no-filters", file])
            .output()
            .unwrap();
        assert_eq!(name, String::from_utf8_lossy(&said.stdout).trim());
    }
}
