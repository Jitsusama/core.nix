//! The check's cases: the merge's folder laid afresh and alone and
//! the check run in it, what each end is read as, how much of a
//! failure is said, and a folder another ask holds.

use std::cell::RefCell;
use std::path::PathBuf;

use super::super::super::tests::laid;
use super::*;
use crate::tests::{git_in, scratch};

/// A repository, a main and a head that each lay a file of their own
/// under the folder, the tree git merges them as, and a folder beside
/// the repository for the check's own.
struct Laid {
    repo: PathBuf,
    main: String,
    head: String,
    tree: String,
    root: PathBuf,
}

impl Laid {
    fn merge(&self) -> Merge<'_> {
        Merge {
            repo: &self.repo,
            main: &self.main,
            commit: &self.head,
            tree: &self.tree,
        }
    }

    fn remove(&self) {
        fs::remove_dir_all(&self.repo).unwrap();
        fs::remove_dir_all(&self.root).unwrap();
    }
}

fn lay_out(name: &str) -> Laid {
    let repo = scratch(name);
    let stood = [
        ("mycelium/Cargo.toml", "# a crate\n"),
        ("mycelium/src/a.rs", "// a\n"),
        ("mycelium/src/old.rs", "// old\n"),
        ("outside.txt", "outside\n"),
    ];
    let base = laid(&repo, &stood);
    let head = laid(&repo, &[("mycelium/src/h.rs", "// the head's\n")]);
    git_in(&repo, &["checkout", "-q", &base]);
    git_in(&repo, &["rm", "-q", "mycelium/src/old.rs"]);
    let main = laid(&repo, &[("mycelium/src/m.rs", "// main's\n")]);
    let tree = git_in(&repo, &["merge-tree", "--write-tree", &main, &head]);
    let root = repo.with_extension("fourth");
    Laid {
        repo,
        main,
        head,
        tree,
        root,
    }
}

/// What makes a command that has `sh` run `script`, whatever flake it
/// is handed, in a session's environment.
fn sh(script: &'static str) -> impl Fn(&str) -> Command {
    move |_| {
        let mut sh = Command::new("sh");
        sh.args(["-c", script]).env("PI_CODING_AGENT", "1");
        sh
    }
}

#[test]
fn the_merges_folder_is_laid_afresh_and_alone_and_the_check_run_in_it() {
    let laid = lay_out("check-laid");
    let stale = laid.root.join("tree/mycelium/src/stale.rs");
    fs::create_dir_all(stale.parent().unwrap()).unwrap();
    fs::write(&stale, "// of an earlier ask\n").unwrap();
    let handed = RefCell::new(Vec::new());
    let seen = sh(
        "{ pwd; find .. -type f | sort; echo \"$CARGO_TARGET_DIR\"; \
                   echo \"${PI_CODING_AGENT-no session}\"; } > ../../seen",
    );
    let shell = |at: &str| {
        handed.borrow_mut().push(at.to_owned());
        seen(at)
    };
    let checked = over(&laid.root, &laid.merge(), &shell);
    let seen = fs::read_to_string(laid.root.join("seen")).unwrap_or_default();
    let lands = crate::ready::merged::lands_as(&laid.repo, &laid.main, &laid.head).unwrap();
    let top = git_in(&laid.repo, &["rev-parse", "--show-toplevel"]);
    let root = fs::canonicalize(&laid.root).unwrap();
    laid.remove();
    assert!(
        matches!(checked, Ok(Checked::Passed(_))),
        "a check that ended 0 wasn't read as a pass: {checked:?}"
    );
    assert_eq!(
        handed.into_inner(),
        [format!("git+file://{top}?rev={lands}#mycelium")],
        "the shell wasn't asked once, of the flake at the commit the merge lands as"
    );
    let files = ["Cargo.toml", "src/a.rs", "src/h.rs", "src/m.rs"]
        .map(|file| format!("../mycelium/{file}"));
    assert_eq!(
        seen.lines().collect::<Vec<_>>(),
        [
            root.join("tree/mycelium").to_str().unwrap(),
            &files[0],
            &files[1],
            &files[2],
            &files[3],
            root.join("target").to_str().unwrap(),
            "no session",
        ],
        "the check didn't run in the merge's folder, laid afresh with the files of both \
         and none from outside it or from an earlier ask, building into the kept target \
         folder with no session's cargo"
    );
}

#[test]
fn each_end_is_read_as_what_it_is() {
    let said = "warning: unused\nerror: no such crate\n\n";
    let stopped = || Checked::Unrun("it wasn't done within 900 seconds and was stopped".to_owned());
    assert_eq!(
        [
            read(Some(0), 3, said),
            read(Some(124), 3, said),
            read(Some(137), 3, said),
            read(Some(90), 3, said),
            read(Some(1), 3, ""),
            read(None, 3, said),
        ],
        [
            Checked::Passed(3),
            stopped(),
            stopped(),
            Checked::Unrun(
                "cargo couldn't fetch the crates that tree's lock names: error: no such crate"
                    .to_owned()
            ),
            Checked::Unrun(
                "what ran it ended 1 in 3 s, which is no end of a check: it said nothing"
                    .to_owned()
            ),
            Checked::Unrun("what ran it was ended by a signal after 3 s".to_owned()),
        ],
        "an end that is no failed check was read as one, or a pass as none"
    );
}

#[test]
fn a_failed_check_says_cargos_last_error_lines_bounded_in_count_and_bytes() {
    let long = "\u{e9}".repeat(150);
    let wrong = [1, 2, 3, 4, 5, 6]
        .map(|number| format!("error[E{number}]: wrong\n  --> src/a.rs:{number}:1\n   |\n"))
        .concat();
    let said = format!("   Compiling mycelium v0.1.0\n{wrong}warning: {long}\nerror: {long}\n");
    let failed = read(Some(101), 40, &said);
    let kept = format!("error: {}", "\u{e9}".repeat(96));
    assert_eq!(
        failed,
        Checked::Failed {
            seconds: 40,
            said: format!(
                "--> src/a.rs:3:1; error[E4]: wrong; --> src/a.rs:4:1; error[E5]: wrong; \
                 --> src/a.rs:5:1; error[E6]: wrong; --> src/a.rs:6:1; {kept}"
            ),
        },
        "a failed check didn't say the last eight lines that name an error or where one \
         lies, each cut to 200 bytes at a whole letter"
    );
    assert_eq!(
        read(Some(101), 1, "note: nothing more\n"),
        Checked::Failed {
            seconds: 1,
            said: "cargo named no error".to_owned(),
        },
        "a failed check that named no error wasn't said so"
    );
}

#[test]
fn a_check_that_fails_in_the_folder_is_a_failure_with_what_it_said() {
    let laid = lay_out("check-failed");
    let fails = sh("test -f src/h.rs || exit 3; echo 'error: boom' >&2; \
                    echo '  --> src/h.rs:1:1' >&2; exit 101");
    let checked = over(&laid.root, &laid.merge(), &fails);
    laid.remove();
    assert!(
        matches!(
            &checked,
            Ok(Checked::Failed { said, .. }) if said == "error: boom; --> src/h.rs:1:1"
        ),
        "a check that ended as cargo does at a target that doesn't compile wasn't read as \
         a failure with its lines: {checked:?}"
    );
}

#[test]
fn a_folder_another_ask_holds_is_no_check() {
    let laid = lay_out("check-held");
    fs::create_dir_all(&laid.root).unwrap();
    let held = File::create(laid.root.join("lock")).unwrap();
    held.lock().unwrap();
    let never = |_: &str| -> Command { panic!("a check ran in a folder another ask holds") };
    let checked = over(&laid.root, &laid.merge(), &never);
    drop(held);
    laid.remove();
    assert!(
        checked
            .as_ref()
            .is_err_and(|why| why.starts_with("another ask's check holds ")
                && why.ends_with(", one at a time")),
        "a folder another ask holds wasn't said to be held: {checked:?}"
    );
}
