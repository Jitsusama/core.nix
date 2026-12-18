//! The check's cases: the merge's folder laid afresh and alone and
//! the check run in it, what each end is read as, how much of a
//! failure is said, and a folder another ask holds.

use std::cell::RefCell;
use std::os::unix::fs::PermissionsExt;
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
        ("flake.nix", "{ }\n"),
        ("flake.lock", "{ }\n"),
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
        sh.args(["-c", script])
            .env("PI_CODING_AGENT", "1")
            .env("PI_SESSION_ID", "0198-a");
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
                   echo \"${PI_CODING_AGENT-no session}\"; \
                   echo \"${PI_SESSION_ID-nor a hosted one}\"; } > ../../seen",
    );
    let shell = |at: &str| {
        handed.borrow_mut().push(at.to_owned());
        seen(at)
    };
    let checked = over(&laid.root, &laid.merge(), &shell);
    let seen = fs::read_to_string(laid.root.join("seen")).unwrap_or_default();
    let lands = crate::ready::merged::lands_as(&laid.repo, &laid.main, &laid.head).unwrap();
    let top = git_in(&laid.repo, &["rev-parse", "--show-toplevel"]);
    // The shell says its folder as the disk has it, and the target's
    // as it was handed, which a temporary folder behind a link tells
    // apart.
    let root = fs::canonicalize(&laid.root).unwrap();
    let handed_as = std::path::absolute(&laid.root).unwrap();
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
            handed_as.join("target").to_str().unwrap(),
            "no session",
            // A hosted session says itself by this alone, and the tree's
            // shell hands its cargo to nix-offload as well.
            "nor a hosted one",
        ],
        "the check didn't run in the merge's folder, laid afresh with the files of both \
         and none from outside it or from an earlier ask, building into the kept target \
         folder with no session's cargo"
    );
}

#[test]
fn a_check_that_passed_isnt_run_again_on_a_tree_that_compiles_alike() {
    let laid = lay_out("check-once");
    let runs = std::cell::Cell::new(0);
    let ran = &runs;
    let ends = |ended: fn() -> Checked| {
        move |_: &Merge| {
            ran.set(ran.get() + 1);
            ended()
        }
    };
    let (passes, fails) = (
        ends(|| Checked::Passed(3)),
        ends(|| Checked::Unrun("it was run".to_owned())),
    );
    let unkept = once(&laid.root, &laid.merge(), &fails);
    let first = once(&laid.root, &laid.merge(), &passes);
    let again = once(&laid.root, &laid.merge(), &fails);
    // Main moves a file beside the crate: another tree, the same crate.
    git_in(&laid.repo, &["checkout", "-q", &laid.main]);
    let beside = super::super::super::tests::laid(&laid.repo, &[("outside.txt", "moved\n")]);
    let merged = |main: &str| {
        git_in(
            &laid.repo,
            &["merge-tree", "--write-tree", main, &laid.head],
        )
    };
    let apart = merged(&beside);
    let of = |main: &'_ str, tree: &'_ str| {
        once(
            &laid.root,
            &Merge {
                repo: &laid.repo,
                main,
                commit: &laid.head,
                tree,
            },
            &fails,
        )
    };
    let alike = of(&beside, &apart);
    // Main moves the flake, or its lock: another shell may build it.
    let moved = |file: &str| {
        git_in(&laid.repo, &["checkout", "-q", &laid.main]);
        let main = super::super::super::tests::laid(&laid.repo, &[(file, "{ moved = 1; }\n")]);
        of(&main, &merged(&main))
    };
    let shells = [moved("flake.nix"), moved("flake.lock")];
    // Main moves a file of the crate: it compiles otherwise.
    let within =
        super::super::super::tests::laid(&laid.repo, &[("mycelium/src/m.rs", "// moved\n")]);
    let other = of(&within, &merged(&within));
    let ran = runs.get();
    laid.remove();
    assert_eq!(
        (unkept, first, again, alike),
        (
            Checked::Unrun("it was run".to_owned()),
            Checked::Passed(3),
            Checked::Kept(laid.tree.clone()),
            Checked::Kept(laid.tree.clone()),
        ),
        "a check that didn't pass was kept as one, a pass wasn't kept, or a tree whose \
         crate, flake and lock are a passed tree's was checked again"
    );
    assert_ne!(
        apart, laid.tree,
        "the case's main moved nothing beside the crate"
    );
    let unrun = || Checked::Unrun("it was run".to_owned());
    assert_eq!(
        (other, shells, ran),
        (unrun(), [unrun(), unrun()], 5),
        "a tree whose crate, flake or lock main moved wasn't checked, or a kept pass ran \
         the check"
    );
}

#[test]
fn a_damaged_line_of_the_kept_passes_hides_no_good_one_after_it() {
    let laid = lay_out("fourth-damaged");
    let first = once(&laid.root, &laid.merge(), &|_| Checked::Passed(3));
    let file = laid.root.join(PASSED);
    let good = fs::read_to_string(&file).unwrap_or_default();
    let key = good.trim_end().rsplit_once(' ').map_or("", |(key, _)| key);
    let damaged = format!("{key} \n{key} no tree\n{good}");
    let wrote = fs::write(&file, damaged);
    let again = once(&laid.root, &laid.merge(), &|_| {
        Checked::Unrun("it was run".to_owned())
    });
    laid.remove();
    assert!(wrote.is_ok(), "the case's file wasn't written: {wrote:?}");
    assert_eq!(
        (first, again),
        (Checked::Passed(3), Checked::Kept(laid.tree.clone())),
        "a line that names no tree hid the pass kept under it, or was read as one"
    );
}

#[test]
fn a_pass_kept_of_the_compile_alone_is_no_pass_of_the_lint() {
    let laid = lay_out("fourth-compiled");
    let first = once(&laid.root, &laid.merge(), &|_| Checked::Passed(3));
    // What `cargo check` passed on was kept in `passed`, before
    // clippy took its place: a tree that compiles may hold a line
    // clippy refuses.
    let moved = fs::rename(laid.root.join(PASSED), laid.root.join("passed"));
    let again = once(&laid.root, &laid.merge(), &|_| {
        Checked::Unrun("it was run".to_owned())
    });
    laid.remove();
    assert!(moved.is_ok(), "the case's file wasn't moved: {moved:?}");
    assert_eq!(
        (first, again),
        (Checked::Passed(3), Checked::Unrun("it was run".to_owned())),
        "a tree `cargo check` passed on, kept before clippy took its place, was read as \
         one clippy passed on"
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
            read(Some(137), 900, said),
            read(Some(137), 3, said),
            read(Some(90), 3, said),
            read(Some(101), 3, said),
            read(Some(1), 3, ""),
            read(None, 3, said),
        ],
        [
            Checked::Passed(3),
            stopped(),
            stopped(),
            Checked::Unrun(
                "what ran it was killed after 3 s, short of its 900, as a machine out of \
                 memory kills"
                    .to_owned()
            ),
            Checked::Unrun(
                "cargo couldn't fetch the crates that tree's lock names: error: no such crate"
                    .to_owned()
            ),
            Checked::Unrun(
                "cargo ended 101 in 3 s and named no line of that tree an error lies at, as \
                 a machine short of memory or disk ends it: error: no such crate"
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
    let said = format!(
        "   Compiling mycelium v0.1.0\n{wrong}warning: {long}\n  --> src/w.rs:1:1\nerror: \
         {long}\n  --> src/b.rs:9:9\nerror: could not compile `mycelium` (lib)\n"
    );
    let failed = read(Some(101), 40, &said);
    let kept = format!("error: {}", "\u{e9}".repeat(96));
    assert_eq!(
        failed,
        Checked::Failed {
            seconds: 40,
            said: format!(
                "error[E4]: wrong; --> src/a.rs:4:1; error[E5]: wrong; --> src/a.rs:5:1; \
                 error[E6]: wrong; --> src/a.rs:6:1; {kept}; --> src/b.rs:9:9"
            ),
        },
        "a failed check didn't say the last eight lines that name an error with where it \
         lies, each cut to 200 bytes at a whole letter, and no warning's place"
    );
}

#[test]
fn a_shell_with_no_lint_of_the_checks_is_told_as_one_and_is_no_failure() {
    let said = "sh: line 1: lints-as-mycelium-passes-clippy: command not found\n";
    assert_eq!(
        read(Some(127), 4, said),
        Checked::Unrun(
            "what ran it ended 127 in 4 s, as a shell ends it that has no \
             `lints-as-mycelium-passes-clippy` on its path, which the crate's shell has \
             from the commit main's check first carried that program: sh: line 1: \
             lints-as-mycelium-passes-clippy: command not found"
                .to_owned()
        ),
        "a shell that holds no lint of the check's wasn't told as one, with what it said"
    );
}

#[test]
fn a_line_clippy_refuses_is_a_failure_said_in_the_lints_own_lines() {
    // As clippy said it of main on 17 December 2026, where two heads
    // each passed it alone.
    let said = "    Checking mycelium v0.1.0 (/t/mycelium)\n\
         error: large future with a size of 16408 bytes\n   \
         --> src/node/tests/ended_reopens.rs:196:33\n    |\n\
         196 |     let ended = reopened(&node).await;\n    \
         |                 ^^^^^^^^^^^^^^^ help: consider `Box::pin` on it\n    |\n    \
         = note: `-D clippy::large-futures` implied by `-D warnings`\n\n\
         error: could not compile `mycelium` (lib test) due to 1 previous error\n";
    assert_eq!(
        read(Some(101), 212, said),
        Checked::Failed {
            seconds: 212,
            said: "error: large future with a size of 16408 bytes; --> \
                   src/node/tests/ended_reopens.rs:196:33"
                .to_owned(),
        },
        "a line clippy refuses wasn't read as a failure of the tree's, said by the lint's \
         own line and where it lies"
    );
}

#[test]
fn only_an_error_of_the_trees_own_is_a_failure() {
    let placed = "error[E0425]: cannot find value `gone`\n --> src/a.rs:3:5\n";
    let stale = "error: the lock file /t/Cargo.lock needs to be updated but --locked was \
                 passed to prevent this";
    let unrun = |ended: Checked| matches!(ended, Checked::Unrun(_));
    assert!(
        unrun(read(Some(101), 1, "note: nothing more\n")),
        "an end of 101 that named no error of the tree's read as a failure"
    );
    let machines = [
        "error: could not compile `mycelium` (lib)\nCaused by:\n  process didn't exit \
         successfully: `rustc` (signal: 9, SIGKILL: kill)\n",
        "error: failed to write /t/target/x.rmeta: No space left on device (os error 28)\n",
        "error: internal compiler error: unexpected region\n --> src/a.rs:1:1\n",
    ];
    for machine in machines {
        assert!(
            unrun(read(Some(101), 9, &format!("{placed}{machine}"))),
            "a check the machine failed read as a failure of the tree's: {machine}"
        );
    }
    assert_eq!(
        [read(Some(90), 2, placed), read(Some(90), 2, stale)],
        [
            "error[E0425]: cannot find value `gone`; --> src/a.rs:3:5",
            stale
        ]
        .map(|said| Checked::Failed {
            seconds: 2,
            said: said.to_owned()
        }),
        "a manifest cargo can't read or a lock it won't take, met behind a fetch that \
         failed, wasn't read as a failure of the tree's"
    );
}

#[test]
fn the_shell_is_bounded_as_a_group_and_checks_whatever_the_fetch_said() {
    let shell = shell("git+file:///r?rev=abc#mycelium");
    let words: Vec<String> = shell
        .get_args()
        .map(|word| word.to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        shell.get_program(),
        "timeout",
        "the check isn't run by what stops it at its bound"
    );
    let flake = "git+file:///r?rev=abc#mycelium";
    assert_eq!(
        words,
        [
            "-k", "10", "900", "nix", "develop", flake, "-c", "sh", "-c", SCRIPT
        ],
        "the check isn't stopped at its bound as a group, in the shell of the flake it \
         is handed, running the fetch and the check"
    );
    // A cargo that ends its fetch as the case says and is asked
    // nothing else, and the shell's own lint, a program on its path
    // as the crate's shell has it, since a shell may refuse a
    // function a name with a hyphen: it ends as the case says and
    // says what it was handed.
    let bin = std::env::temp_dir().join(format!("merge-net-check-lint-{}", std::process::id()));
    let lint = bin.join("lints-as-mycelium-passes-clippy");
    fs::create_dir_all(&bin).unwrap();
    fs::write(&lint, "#!/bin/sh\necho \"handed $*\"\nexit \"$ENDS\"\n").unwrap();
    fs::set_permissions(&lint, fs::Permissions::from_mode(0o755)).unwrap();
    let path = std::env::var("PATH").unwrap_or_default();
    let ends = |fetch: u8, check: u8| {
        let cargo = format!(
            "cargo() {{ test \"$1\" = fetch && return {fetch}; echo \"cargo $*\"; return 9; }}"
        );
        let ran = Command::new("sh")
            .args(["-c", &format!("{cargo}; {SCRIPT}")])
            .env("PATH", format!("{}:{path}", bin.display()))
            .env("ENDS", check.to_string())
            .output()
            .expect("sh didn't run");
        let asked = String::from_utf8_lossy(&ran.stdout).trim().to_owned();
        (ran.status.code(), asked)
    };
    let ended = [
        ends(0, 0),
        ends(7, 0),
        ends(0, 101),
        ends(7, 101),
        ends(7, 2),
    ];
    fs::remove_dir_all(&bin).unwrap();
    let asked = || "handed --locked".to_owned();
    assert_eq!(
        ended,
        [0, 0, 101, 90, 2].map(|code| (Some(code), asked())),
        "the shell's own lint wasn't run, handed `--locked` alone, whatever the fetch \
         said, or its end wasn't its own but where it failed behind a fetch that failed"
    );
    // The flags are main's check's, which the shell's program holds
    // (mycelium/nix/checks.nix): a word of them here is a copy that
    // parts from the check the day the check moves.
    for word in [
        "cargo clippy",
        "--all-targets",
        "-D",
        "warnings",
        "cargo check",
    ] {
        assert!(
            !SCRIPT.contains(word),
            "what the shell runs holds `{word}`, a word of the lint's own or of the \
             compile it took the place of: {SCRIPT}"
        );
    }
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
