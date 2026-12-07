//! What `ready` weighs at the merge itself. A head behind main merges as
//! it stands where main moved none of its files, on the pass at its own
//! tree. A check that judges the whole tree is moved by every change,
//! though, and that pass doesn't speak for it: on 7 December two changes,
//! each under the held count of repeated lines, merged within minutes of
//! each other, and main counted 10753 against the 10750 it is held at.
//! So the checks `at-the-merge.txt` names are built at what the head
//! lands as: itself where it holds main, else the commit merging it into
//! main makes, written to the repository and named by no ref.
//!
//! They are built on the machine `ready` is asked on, by the checkout's
//! own flake at that commit: a builder elsewhere couldn't fetch a commit
//! nothing has pushed. The list holds only checks that read the tree's
//! text, so each builds in seconds, and one already built at the same
//! tree, as the head's own gate built it, builds nothing.

use std::path::Path;
use std::process::Command;

use crate::state::short;
use crate::{SYSTEM, git, git_at};

/// The checks built at the merge, as `at-the-merge.txt` lists them.
const AT_THE_MERGE: &str = include_str!("../../at-the-merge.txt");

/// Who and when the commit of a merge is said to be made by. Each is
/// fixed, so the same head merged into the same main is the same commit
/// however often it is asked of, and nix reads it once.
const MADE: [(&str, &str); 6] = [
    ("GIT_AUTHOR_NAME", "merge-net"),
    ("GIT_AUTHOR_EMAIL", "merge-net@localhost"),
    ("GIT_AUTHOR_DATE", "2000-01-01T00:00:00Z"),
    ("GIT_COMMITTER_NAME", "merge-net"),
    ("GIT_COMMITTER_EMAIL", "merge-net@localhost"),
    ("GIT_COMMITTER_DATE", "2000-01-01T00:00:00Z"),
];

/// How many of a failed build's last lines are said.
const SAID: usize = 15;

/// The checks built at the merge.
fn checks() -> Vec<&'static str> {
    named_in(AT_THE_MERGE)
}

/// The checks `list` names: each line that isn't blank or a comment.
fn named_in(list: &str) -> Vec<&str> {
    list.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect()
}

/// Refuses `commit` where a check judging the whole tree doesn't pass at
/// what it lands on `main` as, saying what nix said.
pub fn weighed(commit: &str, main: &str) -> Result<(), String> {
    let top = git(&["rev-parse", "--show-toplevel"])?;
    weighed_by(Path::new("."), commit, main, &|lands, checks| {
        built(&mut Command::new("nix"), &top, lands, checks)
    })
}

/// Builds the checks it is given at the commit it is given.
type Build<'a> = &'a dyn Fn(&str, &[&str]) -> Result<(), String>;

/// [`weighed`] in the repository at `repo`, by `build`.
fn weighed_by(repo: &Path, commit: &str, main: &str, build: Build) -> Result<(), String> {
    let lands = lands_as(repo, main, commit)?;
    build(&lands, &checks()).map_err(|why| {
        let (what, mend) = if lands == commit {
            (short(commit).to_owned(), "mend it")
        } else {
            (
                format!(
                    "{} merged into origin's main, {},",
                    short(commit),
                    short(main)
                ),
                "take origin/main in, mend it there",
            )
        };
        format!(
            "the checks that judge the whole tree didn't pass at what {what} lands as, so \
             it can't merge as it stands: {mend} and ask again. nix said: {why}"
        )
    })
}

/// The commit `commit` lands on `main` as in the repository at `repo`:
/// itself where it holds main, else the commit merging it into main
/// makes, which is written and named by no ref.
fn lands_as(repo: &Path, main: &str, commit: &str) -> Result<String, String> {
    // Asked for as a commit the repository holds: a full name git
    // doesn't hold is otherwise given back as it was asked.
    let held = |rev: &str| {
        git_at(
            repo,
            &["rev-parse", "--verify", &format!("{rev}^{{commit}}")],
        )
    };
    let (main, commit) = (held(main)?, held(commit)?);
    if git_at(repo, &["merge-base", &main, &commit])? == main {
        return Ok(commit);
    }
    let ran = |command: &mut Command| {
        command
            .output()
            .map_err(|error| format!("git didn't run: {error}"))
    };
    let merged = ran(Command::new("git").arg("-C").arg(repo).args([
        "merge-tree",
        "--write-tree",
        &main,
        &commit,
    ]))?;
    let said = String::from_utf8_lossy(&merged.stdout);
    let tree = said.lines().next().unwrap_or_default();
    let between = format!("{} into origin's main, {}", short(&commit), short(&main));
    match merged.status.code() {
        Some(0) if !tree.is_empty() => {}
        // A conflict exits 1 and writes a tree with its markers in.
        Some(1) => {
            return Err(format!(
                "merging {between}, conflicts, so it can't merge as it stands: take \
                 origin/main in"
            ));
        }
        _ => {
            return Err(format!(
                "git couldn't merge {between}, to weigh what it lands as: {}",
                String::from_utf8_lossy(&merged.stderr).trim()
            ));
        }
    }
    // Never signed: nothing reads it but nix, and a key asked for here
    // would hold `ready` on a prompt.
    let made = ran(Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["commit-tree", "--no-gpg-sign", tree, "-p", &main, "-p"])
        .args([&commit, "-m", "What merge-net ready weighs"])
        .envs(MADE))?;
    let lands = String::from_utf8_lossy(&made.stdout).trim().to_owned();
    if !made.status.success() || lands.is_empty() {
        return Err(format!(
            "git couldn't write the commit merging {between}, to weigh what it lands as: {}",
            String::from_utf8_lossy(&made.stderr).trim()
        ));
    }
    Ok(lands)
}

/// What `nix` is given to build `checks` at `lands`, a commit of the
/// checkout at `top`.
fn build_args(top: &str, lands: &str, checks: &[&str]) -> Vec<String> {
    let mut arguments = vec!["build".to_owned(), "--no-link".to_owned()];
    arguments.extend(
        checks
            .iter()
            .map(|check| format!("git+file://{top}?rev={lands}#checks.{SYSTEM}.{check}")),
    );
    arguments
}

/// Build `checks` at `lands` with `nix`, giving the last lines of what
/// it said where it fails.
fn built(nix: &mut Command, top: &str, lands: &str, checks: &[&str]) -> Result<(), String> {
    let ran = nix
        .args(build_args(top, lands, checks))
        .output()
        .map_err(|error| {
            format!(
                "{} didn't run: {error}",
                nix.get_program().to_string_lossy()
            )
        })?;
    if ran.status.success() {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&ran.stderr);
    let lines: Vec<&str> = said.lines().collect();
    let last = lines[lines.len().saturating_sub(SAID)..].join("\n");
    Err(format!("{}, saying:\n{last}", ran.status))
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::fs;
    use std::path::PathBuf;

    use super::*;
    use crate::tests::git_in;

    /// A repository whose main holds `first`, with a branch `head` cut
    /// there, and what the commit of each is.
    fn repo(name: &str) -> (PathBuf, String) {
        let repo =
            std::env::temp_dir().join(format!("merge-net-merged-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&repo);
        fs::create_dir_all(&repo).unwrap();
        git_in(&repo, &["init", "-q", "-b", "main"]);
        let first = add(&repo, "first", "first\n");
        git_in(&repo, &["branch", "head"]);
        (repo, first)
    }

    /// Commits `words` as `file` on the branch checked out, and gives
    /// the commit.
    fn add(repo: &Path, file: &str, words: &str) -> String {
        fs::write(repo.join(file), words).unwrap();
        git_in(repo, &["add", file]);
        git_in(repo, &["commit", "-qm", file]);
        git_in(repo, &["rev-parse", "HEAD"])
    }

    /// A main that gained `on_main` and a head, cut before it, that
    /// gained `on_head`: the repository, main's commit and the head's.
    fn apart(
        name: &str,
        on_main: (&str, &str),
        on_head: (&str, &str),
    ) -> (PathBuf, String, String) {
        let (repo, _) = repo(name);
        let main = add(&repo, on_main.0, on_main.1);
        git_in(&repo, &["checkout", "-q", "head"]);
        let head = add(&repo, on_head.0, on_head.1);
        (repo, main, head)
    }

    /// Each build asked for: its commit and its checks.
    type Asked = Vec<(String, Vec<String>)>;

    /// What `weighed_by` answers for `head` on `main`, with each build
    /// it asked for, `build` answering each.
    fn weighed_with(
        repo: &Path,
        head: &str,
        main: &str,
        build: &Result<(), String>,
    ) -> (Result<(), String>, Asked) {
        let asked = RefCell::new(Vec::new());
        let weighed = weighed_by(repo, head, main, &|lands, checks| {
            let checks = checks.iter().map(|check| (*check).to_owned()).collect();
            asked.borrow_mut().push((lands.to_owned(), checks));
            build.clone()
        });
        (weighed, asked.into_inner())
    }

    #[test]
    fn a_head_behind_main_is_weighed_at_the_merge_of_the_two() {
        // On 7 December two changes each under the held count of
        // repeated lines merged over it together: each was weighed at
        // its own tree, which lacked the other's lines.
        let (repo, main, head) = apart("behind", ("m", "main's\n"), ("h", "the head's\n"));
        let (weighed, asked) = weighed_with(&repo, &head, &main, &Ok(()));
        assert_eq!(weighed, Ok(()), "a merge whose checks pass was refused");
        let [(lands, checks)] = asked.as_slice() else {
            panic!("the checks were built other than once: {asked:?}");
        };
        assert!(
            checks.contains(&"no-change-raises-a-held-count".to_owned()),
            "the held counts weren't among the checks built: {checks:?}"
        );
        assert_eq!(
            git_in(&repo, &["ls-tree", "--name-only", lands]),
            "first\nh\nm",
            "the checks weren't built at a tree holding both sides"
        );
        assert_eq!(
            git_in(&repo, &["rev-list", "--parents", "-1", lands]),
            format!("{lands} {main} {head}"),
            "what was built isn't main with the head merged into it"
        );
        assert_eq!(
            git_in(&repo, &["show", "-s", "--format=%an %at %cn %ct", lands]),
            "merge-net 946684800 merge-net 946684800",
            "the merge is written as made by another, or at another time, at each ask"
        );
        assert_eq!(
            lands_as(&repo, &main, &head).as_ref(),
            Ok(lands),
            "asked of again, the same merge was written as another commit"
        );
        fs::remove_dir_all(&repo).unwrap();
    }

    #[test]
    fn a_merge_whose_checks_fail_refuses_the_head_with_what_nix_said() {
        let (repo, main, head) = apart("fails", ("m", "main's\n"), ("h", "the head's\n"));
        let why = "duplicated-lines: 10753 now, held at 10750";
        let (weighed, _) = weighed_with(&repo, &head, &main, &Err(why.to_owned()));
        let said = weighed.expect_err("a merge whose checks fail passed");
        assert!(
            said.contains(&format!(
                "{} merged into origin's main, {}, lands as",
                short(&head),
                short(&main)
            )) && said.contains("take origin/main in, mend it there and ask again")
                && said.ends_with(why),
            "the refusal doesn't name the merge, the way out and what nix said: {said}"
        );
        fs::remove_dir_all(&repo).unwrap();
    }

    #[test]
    fn a_head_that_holds_main_is_weighed_as_itself() {
        // Its merge is its own tree, which its gate built the checks at.
        let (repo, main) = repo("on-main");
        git_in(&repo, &["checkout", "-q", "head"]);
        let head = add(&repo, "h", "the head's\n");
        let (weighed, asked) = weighed_with(&repo, &head, &main, &Err("red".to_owned()));
        assert_eq!(
            asked.iter().map(|(lands, _)| lands).collect::<Vec<_>>(),
            [&head],
            "a head on main was weighed at another commit than itself"
        );
        let said = weighed.expect_err("a head whose checks fail passed");
        assert!(
            said.contains(&format!("at what {} lands as", short(&head)))
                && said.contains(": mend it and ask again"),
            "a head on main was told to take main in, or wasn't named: {said}"
        );
        fs::remove_dir_all(&repo).unwrap();
    }

    #[test]
    fn a_head_that_conflicts_with_main_is_refused_and_nothing_is_built() {
        let (repo, main, head) = apart("conflicts", ("first", "main's\n"), ("first", "its\n"));
        let (weighed, asked) = weighed_with(&repo, &head, &main, &Ok(()));
        assert_eq!(
            asked,
            Vec::new(),
            "checks were built for a merge that can't be made"
        );
        let said = weighed.expect_err("a head that conflicts with main passed");
        assert!(
            said.contains("conflicts, so it can't merge as it stands: take origin/main in"),
            "the refusal doesn't say the two conflict: {said}"
        );
        fs::remove_dir_all(&repo).unwrap();
    }

    #[test]
    fn a_commit_git_doesnt_hold_is_said_and_nothing_is_built() {
        let (repo, main) = repo("unheld");
        let gone = "0123456789abcdef0123456789abcdef01234567";
        let (weighed, asked) = weighed_with(&repo, gone, &main, &Ok(()));
        assert_eq!(asked, Vec::new(), "checks were built at no commit");
        let said = weighed.expect_err("a head git doesn't hold passed");
        assert!(
            said.contains("rev-parse --verify") && said.contains(gone),
            "the refusal doesn't say what git couldn't read: {said}"
        );
        fs::remove_dir_all(&repo).unwrap();
    }

    #[test]
    fn the_merge_is_written_unsigned_where_every_commit_is_to_be_signed() {
        // A key asked for here would hold ready on a prompt.
        let (repo, main, head) = apart("unsigned", ("m", "main's\n"), ("h", "the head's\n"));
        git_in(&repo, &["config", "commit.gpgsign", "true"]);
        git_in(&repo, &["config", "gpg.program", "/nonexistent/gpg"]);
        let lands = lands_as(&repo, &main, &head);
        assert!(
            lands.as_ref().is_ok_and(|lands| *lands != head),
            "the merge wasn't written where commits are signed: {lands:?}"
        );
        fs::remove_dir_all(&repo).unwrap();
    }

    #[test]
    fn each_check_is_asked_of_the_checkouts_own_flake_at_the_commit() {
        assert_eq!(
            build_args("/a/checkout", "abc", &["one", "two"]),
            [
                "build",
                "--no-link",
                "git+file:///a/checkout?rev=abc#checks.x86_64-linux.one",
                "git+file:///a/checkout?rev=abc#checks.x86_64-linux.two",
            ],
            "nix is asked for other than each check at the commit"
        );
    }

    #[test]
    fn the_list_names_each_check_and_no_comment() {
        assert_eq!(
            named_in("# What is built.\n\n  one  \n#two\nthree\n"),
            ["one", "three"],
            "a blank line or a comment was read as a check, or a check wasn't"
        );
        let checks = checks();
        assert!(
            checks.len() >= 5 && checks.contains(&"every-long-file-says-why"),
            "the list built into the program reads as other than its checks: {checks:?}"
        );
    }

    /// A shell that runs `script` in nix's place, with what nix would
    /// be given after it.
    fn stand_in(script: &str) -> Command {
        let mut shell = Command::new("sh");
        shell.args(["-c", script, "nix"]);
        shell
    }

    #[test]
    fn a_build_that_fails_says_how_it_ended_and_its_last_lines() {
        let script = "echo \"$@\" >&2; i=0; while [ $i -lt 40 ]; do echo \"line $i\" >&2; \
                      i=$((i+1)); done; exit 3";
        let built = built(&mut stand_in(script), "/a/checkout", "abc", &["one"]);
        let said = built.expect_err("a build that failed passed");
        assert!(
            said.starts_with("exit status: 3, saying:\nline 25\n") && said.ends_with("\nline 39"),
            "the failure doesn't say how the build ended, then its last fifteen lines: {said}"
        );
    }

    #[test]
    fn a_build_is_given_each_check_and_passes_where_it_does() {
        let script = "[ \"$*\" = 'build --no-link \
                      git+file:///a/checkout?rev=abc#checks.x86_64-linux.one' ]";
        assert_eq!(
            built(&mut stand_in(script), "/a/checkout", "abc", &["one"]),
            Ok(()),
            "a build that passed was refused, or was given other than the check"
        );
        let nix = &mut Command::new("/nonexistent/nix");
        let said = built(nix, "/a/checkout", "abc", &["one"])
            .expect_err("a program that isn't there passed");
        assert!(
            said.starts_with("/nonexistent/nix didn't run: "),
            "a program that didn't run isn't said to: {said}"
        );
    }
}
