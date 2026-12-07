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
//! tree on this machine builds nothing. On 7 December the five took
//! under three seconds at a commit nix hadn't read, the evaluation
//! holding 270 MB, from a clone and from a linked tree alike; where the
//! store lacks code-health, which two of them run, it is built first.
//!
//! A machine that doesn't build for the checks' system weighs nothing
//! and says so: a Mac asked `ready` would otherwise refuse every head
//! for a builder it lacks. A check the merge doesn't have is said and
//! passed over, so a change that renames or drops one can land with the
//! program main builds. Every other way the build fails refuses the
//! head, and the refusal's last line says what to do on its own, since
//! lock-follows keeps only that line. Main is then built too: where it
//! fails as well the fault isn't the head's alone, and the line says so
//! rather than sending each writer behind a red main to mend it.

use std::path::Path;
use std::process::{Command, Output};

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

/// How long the build may take, in seconds, before it is stopped: the
/// checks take seconds, and code-health built first takes minutes, so
/// one past fifteen waits on something that isn't coming.
const WITHIN: &str = "900";

/// How `timeout` ends when it stopped what it ran, and when it had to
/// kill it ten seconds on.
const STOPPED: [i32; 2] = [124, 137];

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
    use std::env::consts::{ARCH, OS};
    if let Some(unweighed) = built_elsewhere(OS, ARCH) {
        eprintln!(
            "merge-net: what {} lands as isn't weighed: {unweighed}",
            short(commit)
        );
        return Ok(());
    }
    let top = git(&["rev-parse", "--show-toplevel"])?;
    weighed_by(Path::new("."), commit, main, &|lands, checks| {
        eprintln!(
            "merge-net: building the {} checks that judge the whole tree at {}, here",
            checks.len(),
            short(lands)
        );
        built(&bounded, &top, lands, checks)
    })
}

/// Nix, stopped where it isn't done `WITHIN` and killed ten seconds on
/// where it doesn't stop. In the foreground: left to itself `timeout`
/// takes what it runs into a group of its own, so a Ctrl-C at ready's
/// terminal never reached nix, and the build ran on unseen.
fn bounded() -> Command {
    let mut nix = Command::new("timeout");
    nix.args(["--foreground", "-k", "10", WITHIN, "nix"]);
    nix
}

/// Why a machine of `os` and `arch` builds none of the checks, or none
/// where it builds for their system.
fn built_elsewhere(os: &str, arch: &str) -> Option<String> {
    let here = format!("{arch}-{os}");
    (here != SYSTEM).then(|| {
        format!(
            "the checks that judge the whole tree are built for {SYSTEM}, and this machine \
             is {here}, so the net is the first to build them, after the merge"
        )
    })
}

/// Builds the checks it is given at the commit it is given.
type Build<'a> = &'a dyn Fn(&str, &[&str]) -> Result<(), String>;

/// [`weighed`] in the repository at `repo`, by `build`.
fn weighed_by(repo: &Path, commit: &str, main: &str, build: Build) -> Result<(), String> {
    let lands = lands_as(repo, main, commit)?;
    build(&lands, &checks()).map_err(|why| {
        // Asked only once the head is refused, so a head that passes
        // pays nothing for it.
        let mains = build(main, &checks()).is_err();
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
        let head = short(commit);
        let way_out = if mains {
            format!(
                "{head} can't merge as it stands, and not for a fault of its own alone: they \
                 don't build at origin's main, {}, either. Where main fails one, whoever \
                 broke it or this head mends it, and every head behind main waits; where nix \
                 itself failed, ask again once it builds",
                short(main)
            )
        } else {
            format!(
                "{head} can't merge as it stands: where one of the checks failed, {mend} and \
                 ask again; where nix itself failed, ask again once it builds"
            )
        };
        format!(
            "the checks that judge the whole tree weren't built at what {what} lands as: \
             {why}\n{way_out}"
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

/// Makes the command that runs nix, before what nix is given.
type Nix<'a> = &'a dyn Fn() -> Command;

/// Build `checks` at `lands` with `nix`, giving the last lines of what
/// it said where it fails. A check the flake at `lands` doesn't have is
/// said and left out, and the rest built again.
fn built(nix: Nix, top: &str, lands: &str, checks: &[&str]) -> Result<(), String> {
    let mut checks = checks.to_vec();
    while !checks.is_empty() {
        let mut nix = nix();
        let ran = nix
            .args(build_args(top, lands, &checks))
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
        let had = checks.len();
        checks.retain(|check| {
            let lacked = lacks(&said, check);
            if lacked {
                eprintln!(
                    "merge-net: {} has no check named {check}, so it isn't built there",
                    short(lands)
                );
            }
            !lacked
        });
        if checks.len() == had {
            return Err(failed(&ran, &said));
        }
    }
    Ok(())
}

/// Whether nix, saying `said`, found no `check` in the flake it was
/// asked of. Read from its words, as it ends 1 for this as for a check
/// that fails; words it changes read as a failure, which refuses. Only
/// a line that opens as nix's own error is read: a check that fails
/// has its log echoed, indented, and the tree's text writes that log.
fn lacks(said: &str, check: &str) -> bool {
    let named = format!("'checks.{SYSTEM}.{check}'");
    said.lines().any(|line| {
        line.starts_with("error: flake ")
            && line.contains("does not provide attribute")
            && line.contains(&named)
    })
}

/// How a build that `ran` and said `said` failed: how it ended, and its
/// last lines.
fn failed(ran: &Output, said: &str) -> String {
    let lines: Vec<&str> = said.lines().collect();
    let last = lines[lines.len().saturating_sub(SAID)..].join("\n");
    let ended = if ran
        .status
        .code()
        .is_some_and(|code| STOPPED.contains(&code))
    {
        format!("stopped, not done within {WITHIN} seconds")
    } else {
        ran.status.to_string()
    };
    format!("{ended}, saying:\n{last}")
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
    /// it asked for of what the head lands as, `build` answering each.
    /// Main's own build, asked once that fails, passes.
    fn weighed_with(
        repo: &Path,
        head: &str,
        main: &str,
        build: &Result<(), String>,
    ) -> (Result<(), String>, Asked) {
        let asked = RefCell::new(Vec::new());
        let weighed = weighed_by(repo, head, main, &|lands, checks| {
            if lands == main {
                return Ok(());
            }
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
        let (first, last) = said.split_once('\n').unwrap_or((&said, ""));
        assert!(
            first.contains(&format!(
                "{} merged into origin's main, {}, lands as: {why}",
                short(&head),
                short(&main)
            )),
            "the refusal doesn't name the merge and what nix said: {said}"
        );
        // lock-follows keeps only the last line of what ready said.
        assert!(
            last.starts_with(&format!("{} can't merge as it stands: ", short(&head)))
                && last.contains("failed, take origin/main in, mend it there and ask again;")
                && last.ends_with("where nix itself failed, ask again once it builds"),
            "the refusal's last line doesn't say what to do on its own: {said}"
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
            said.contains(&format!("at what {} lands as: red\n", short(&head)))
                && said.contains("failed, mend it and ask again;"),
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
    fn only_a_machine_that_builds_the_checks_system_weighs() {
        // A Mac's nix has no builder for them unless one is lent, and
        // every head asked of there would be refused for it.
        assert_eq!(
            built_elsewhere("linux", "x86_64"),
            None,
            "a machine that builds the checks' system weighs nothing"
        );
        for (os, arch) in [("macos", "aarch64"), ("linux", "aarch64")] {
            let unweighed = built_elsewhere(os, arch).unwrap_or_default();
            assert!(
                unweighed.contains(&format!("this machine is {arch}-{os}, so the net")),
                "a machine of {arch}-{os} builds checks it can't, or doesn't say: {unweighed}"
            );
        }
    }

    /// What nix says of a flake that lacks the check `named`.
    fn lacking(named: &str) -> String {
        format!(
            "error: flake 'git+file:///a/checkout?rev=abc' does not provide attribute \
             'packages.x86_64-linux.checks.x86_64-linux.{named}', \
             'legacyPackages.x86_64-linux.checks.x86_64-linux.{named}' or \
             'checks.x86_64-linux.{named}'"
        )
    }

    #[test]
    fn a_check_the_merge_doesnt_have_is_left_out_and_the_rest_built() {
        // A change that renames or drops a listed check is asked of by
        // the program main builds, whose list still names it.
        let kept = std::env::temp_dir().join(format!("merge-net-lacks-{}", std::process::id()));
        let script = format!(
            "echo \"$*\" >> {}; case \"$*\" in *linux.two*) echo \"{}\" >&2; exit 1;; esac",
            kept.display(),
            lacking("two")
        );
        let _ = fs::remove_file(&kept);
        let built = built(
            &|| stand_in(&script),
            "/a/checkout",
            "abc",
            &["one", "two", "three"],
        );
        let asked = fs::read_to_string(&kept).unwrap_or_default();
        let _ = fs::remove_file(&kept);
        assert_eq!(built, Ok(()), "a merge lacking one check was refused");
        let asked: Vec<&str> = asked.lines().collect();
        let [whole, rest] = asked.as_slice() else {
            panic!("nix was asked other than twice: {asked:?}");
        };
        assert!(
            whole.contains("linux.two") && whole.contains("linux.three"),
            "the first ask left a check out: {whole}"
        );
        assert_eq!(
            *rest,
            "build --no-link git+file:///a/checkout?rev=abc#checks.x86_64-linux.one \
             git+file:///a/checkout?rev=abc#checks.x86_64-linux.three",
            "the second ask isn't for each check the merge has"
        );
    }

    #[test]
    fn a_merge_with_none_of_the_checks_passes_and_another_lack_refuses() {
        // nix's words for it aren't always the last it says.
        let lacks_it = format!(
            "echo \"{}\" >&2; echo 'warning: the tree is dirty' >&2; exit 1",
            lacking("one")
        );
        assert_eq!(
            built(&|| stand_in(&lacks_it), "/a/checkout", "abc", &["one"]),
            Ok(()),
            "a merge that has none of the checks was refused"
        );
        // A name the list doesn't hold, or one a listed name begins,
        // is some other fault of the flake's.
        for other in ["one-more", "an-one"] {
            let script = format!("echo \"{}\" >&2; exit 1", lacking(other));
            let said = built(&|| stand_in(&script), "/a/checkout", "abc", &["one"])
                .expect_err("a flake lacking something else passed");
            assert!(
                said.starts_with("exit status: 1, saying:\nerror: flake "),
                "a flake lacking {other} isn't refused with what nix said: {said}"
            );
        }
        assert!(
            !lacks("error: checks.x86_64-linux.one failed", "one")
                && !lacks(&lacking("one").replace("does not provide", "lacks"), "one"),
            "words that aren't nix's for a missing check were read as them"
        );
    }

    #[test]
    fn a_failed_checks_own_words_arent_read_as_nixs_for_a_lack() {
        // A check that fails echoes its log, which the tree's text
        // writes: nix's sentence in it read the check as missing, and
        // the head it failed at passed.
        let script = format!(
            "echo \"error: Cannot build '/nix/store/abc-one.drv'.\" >&2; \
             echo \"       > {}\" >&2; exit 1",
            lacking("one")
        );
        let said = built(&|| stand_in(&script), "/a/checkout", "abc", &["one"])
            .expect_err("a check that failed, echoing nix's words for a lack, passed");
        assert!(
            said.starts_with("exit status: 1, saying:\nerror: Cannot build "),
            "the failure isn't refused with what nix said: {said}"
        );
    }

    #[test]
    fn a_merge_that_fails_where_main_does_too_says_the_fault_may_be_mains() {
        // While main fails one of the checks every head behind it is
        // refused, and each was told to mend it in its own branch.
        let (repo, main, head) = apart("main-red", ("m", "main's\n"), ("h", "the head's\n"));
        let asked = RefCell::new(Vec::new());
        let weighed = weighed_by(&repo, &head, &main, &|lands, _| {
            asked.borrow_mut().push(lands.to_owned());
            Err("red".to_owned())
        });
        let said = weighed.expect_err("a merge whose checks fail passed");
        let asked = asked.into_inner();
        assert!(
            asked.len() == 2 && asked.last() == Some(&main),
            "main wasn't built, once, after the merge failed: {asked:?}"
        );
        let last = said.lines().last().unwrap_or_default();
        assert!(
            last.starts_with(&format!(
                "{} can't merge as it stands, and not for a fault of its own alone: they \
                 don't build at origin's main, {}, either.",
                short(&head),
                short(&main)
            )),
            "the refusal doesn't say main fails them too: {said}"
        );
        fs::remove_dir_all(&repo).unwrap();
    }

    #[test]
    fn nix_is_run_in_the_foreground_and_stopped_at_its_limit() {
        let nix = bounded();
        let given: Vec<_> = nix.get_args().map(|word| word.to_string_lossy()).collect();
        assert_eq!(
            (
                nix.get_program().to_string_lossy().as_ref(),
                given.as_slice()
            ),
            (
                "timeout",
                ["--foreground", "-k", "10", "900", "nix"]
                    .map(Into::into)
                    .as_slice()
            ),
            "nix isn't run under its limit, or a Ctrl-C at ready's terminal can't reach it"
        );
    }

    #[test]
    fn a_build_killed_past_its_limit_says_so() {
        // One that doesn't end at the limit is killed ten seconds on,
        // and that ends otherwise than one that did.
        let said = built(&|| stand_in("exit 137"), "/a", "abc", &["one"])
            .expect_err("a build that was killed passed");
        assert!(
            said.starts_with("stopped, not done within 900 seconds"),
            "a build killed past its limit isn't said to be stopped: {said}"
        );
    }

    #[test]
    fn a_build_stopped_for_taking_too_long_says_so() {
        let said = built(
            &|| stand_in("echo waiting >&2; exit 124"),
            "/a",
            "abc",
            &["one"],
        )
        .expect_err("a build that was stopped passed");
        assert_eq!(
            said, "stopped, not done within 900 seconds, saying:\nwaiting",
            "a build stopped at its limit isn't said to be"
        );
    }

    #[test]
    fn a_build_that_fails_says_how_it_ended_and_its_last_lines() {
        let script = "echo \"$@\" >&2; i=0; while [ $i -lt 40 ]; do echo \"line $i\" >&2; \
                      i=$((i+1)); done; exit 3";
        let built = built(&|| stand_in(script), "/a/checkout", "abc", &["one"]);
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
            built(&|| stand_in(script), "/a/checkout", "abc", &["one"]),
            Ok(()),
            "a build that passed was refused, or was given other than the check"
        );
        let nix = || Command::new("/nonexistent/nix");
        let said = built(&nix, "/a/checkout", "abc", &["one"])
            .expect_err("a program that isn't there passed");
        assert!(
            said.starts_with("/nonexistent/nix didn't run: "),
            "a program that didn't run isn't said to: {said}"
        );
    }
}
