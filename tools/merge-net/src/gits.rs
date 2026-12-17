//! The one way this program starts git, and how it tells two commits
//! to be the same change, so neither turns on its asker's config or
//! folder.
//!
//! With `diff.relative` set, a diff asked below the repository's top
//! names only the files under that folder, from there. A kept weighing
//! asked so said main had moved nothing (`ready/weighed.rs`), and the
//! id two commits are told as the same change by was cut from the
//! files under the folder alone, so two changes alike there read as
//! one. Each git was started where it was needed, and the setting was
//! turned off in one of them.
//!
//! The id was read loosely in two more ways, found by the round on
//! that mend. Its diff went through whatever `textconv` or external
//! diff the asker's config names, so two changes a lossy filter shows
//! alike had one id. And it was taken `--stable`, which drops
//! whitespace: a head amended by whitespace alone, which is code
//! inside a string and in Python or YAML, was the change its earlier
//! run passed. So the diff names its own shape and the id is read
//! verbatim, as a review's already was (`earlier/same.rs`).
//!
//! An id of lines still can't say where in a file they landed, nor
//! tell two changes to a binary file apart, so it only finds the
//! commits worth asking of. Whether one of them is the head's own
//! change is asked of the trees ([`same_tree`]). The merge that asks
//! them is the plain one ([`plain`]), and what that leaves to its
//! asker can cost a pass and never give one: a pass is carried only
//! to the very tree that merge makes.
//!
//! A git started here still heeds `GIT_DIR` and its kin. A hook's
//! leftovers would have it answer for another repository than the
//! folder it is sent to, but a caller may also name a repository on
//! purpose, as nix-offload's exempt calls do to keep git off a `.git`
//! a fenced command wrote, and which of the two an asker's are can't
//! be told from here.
//!
//! The checkout the net keeps under its state is another matter
//! ([`kept`]). A file named `commondir` in a git folder sends git to
//! another folder for its config, hooks, refs and objects, as a
//! linked worktree's does by design, and a fence that holds a clone's
//! config and hooks can't hold a name not yet there. One a session's
//! command planted in the net's checkout would have the net's next
//! fetch read that folder's config and run its hooks as the account,
//! outside any fence. So each git the net sends to its checkout
//! ([`kept`]), and each program it starts there or in a tree cut from
//! it whose git heeds the name ([`beside`]), is told the checkout's
//! own git folder in `GIT_COMMON_DIR`, which outranks the file.
//! changed-checks heeds it in every git it starts. nix-offload heeds
//! it in the gits that find a comparison's base, what the tree
//! changes from it and main's quarantine list, and takes it off the
//! gits that read a tree to send it, so a run that only sends a tree,
//! as an evaluation's `--run` is, is told nothing.
//!
//! Two gits are started elsewhere, and neither reads a diff:
//! crate-reach's search for manifests and the build script's hash.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::state::short;

/// Git, set to name a diff's files from the repository's top whatever
/// its asker's config says, and to shape a diff by what it is asked
/// alone: `GIT_DIFF_OPTS` in an asker's environment gives a diff its
/// lines of context over the count asked for, which moves a change's
/// id and puts context in a patch read with none. It is told to heed
/// what a path asked of it says of its own kind, too: an asker whose
/// shell has git read every path as written would have it find no
/// file by a pattern, and refuse one named as written.
/// `GIT_CONFIG` goes too, by which `git config` reads one file for the tree's config.
pub fn git() -> Command {
    let mut git = Command::new("git");
    git.args(["-c", "diff.relative=false"]);
    git.env_remove("GIT_DIFF_OPTS").env_remove("GIT_CONFIG");
    git.env("GIT_LITERAL_PATHSPECS", "0");
    git
}

/// The tree with no file in it, by the name a repository whose
/// objects are named by SHA-1 gives it, as the one merge-net
/// watches is: git knows it there with nothing written.
pub const NO_FILE: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

/// Git set to merge two commits in the repository at `repo` by the plain merge, the one the
/// host is taken to make, or why none is made there. Each merge `ready` weighs a head by
/// starts here, but the harness's join, made by its run's own words
/// (`ready/harness/join.rs`): read by one call as a clash and by another as a tree, a pair
/// would be weighed at a tree the host never makes.
///
/// Pinned, whatever a tree, its asker's config or the machine says: attributes are read from
/// a tree with no file in it, and neither the asker's list of them, its default driver nor
/// the machine's list is heeded, so a file marked to merge by union clashes as on the host,
/// and one marked `-merge` or `binary` merges by lines, which is what that gives up; renames
/// are followed and line ends left as they are; and a file one side adds in a folder the
/// other renamed is a clash, since git told to follow such a rename carries the file into a
/// folder whose gate never read it.
///
/// No pin reaches a driver the asker's config names `text` or the repository's own
/// `info/attributes`, so where either stands no merge is made (`earlier/unpinned.rs`). Not
/// pinned, and the asker's still: how many renames git looks for and the repository's
/// replace refs. No head writes those.
pub fn plain(repo: &Path) -> Result<Command, String> {
    crate::earlier::unpinned::refused(repo)?;
    let mut git = git();
    git.env("GIT_ATTR_NOSYSTEM", "1")
        .args(["-c", "merge.renames=true", "-c", "merge.renormalize=false"])
        .args(["-c", "merge.directoryRenames=conflict"])
        .args(["-c", "merge.default=text", "-c", "core.attributesFile="])
        .arg("-C")
        .arg(repo)
        .arg(format!("--attr-source={NO_FILE}"));
    Ok(git)
}

/// What names the folder a repository's config, hooks, refs and
/// objects are in, over a `commondir` file in its git folder.
pub const COMMON: &str = "GIT_COMMON_DIR";

/// The git folder of `clone`, a checkout this program made by cloning,
/// named from the root, or why it can't be: git reads a name that
/// isn't as one from the folder it is sent to, where it would name a
/// folder inside the tree, which a commit can make.
pub fn own(clone: &Path) -> Result<PathBuf, String> {
    named(clone, |own| std::path::absolute(own))
}

/// [`own`], its name made whole by `absolute`.
fn named(
    clone: &Path,
    absolute: impl FnOnce(&Path) -> std::io::Result<PathBuf>,
) -> Result<PathBuf, String> {
    let own = clone.join(".git");
    absolute(&own).map_err(|error| {
        format!(
            "{} can't be named from the root, so nothing is started on it: {error}",
            own.display()
        )
    })
}

/// [`git`] sent to `clone`, a checkout this program keeps, with the
/// checkout's own git folder named as the one its config, hooks, refs
/// and objects are in, so a `commondir` file planted there sends it
/// nowhere else; or why that folder can't be named.
pub fn kept(clone: &Path) -> Result<Command, String> {
    let mut git = git();
    git.env(COMMON, own(clone)?).arg("-C").arg(clone);
    Ok(git)
}

/// `program`, to be started in `folder`, which is the checkout `clone`
/// or a tree cut from it, told the checkout's own git folder as
/// [`kept`] tells git: a tree cut from the checkout shares that folder,
/// so the name is true in one. The one way a program whose git heeds
/// the name is started in either.
pub fn beside(program: &str, clone: &Path, folder: &Path) -> Result<Command, String> {
    let mut started = Command::new(program);
    started.env(COMMON, own(clone)?).current_dir(folder);
    Ok(started)
}

/// The files git names for `asked`, which ends each with a NUL (`-z`),
/// in the repo at `repo`: each as the tree has it, with no space cut
/// from either end, so one can be looked for among another answer's.
/// Names in bytes that are no text can't be told apart here, so they
/// are why not rather than names.
pub fn names(repo: &Path, asked: &[&str]) -> Result<HashSet<String>, String> {
    let told = |how: &str| format!("git {} {how}", asked.join(" "));
    let ran = git()
        .arg("-C")
        .arg(repo)
        .args(asked)
        .output()
        .map_err(|error| told(&format!("didn't run: {error}")))?;
    if !ran.status.success() {
        let why = String::from_utf8_lossy(&ran.stderr);
        return Err(told(&format!("failed: {}", why.trim())));
    }
    let said = String::from_utf8(ran.stdout)
        .map_err(|_| told("named a file in bytes that are no text"))?;
    Ok(said
        .split('\0')
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect())
}

/// The shape of the diff a pass's id is read from: no lines of
/// context, and nothing of the asker's colour, external diff or
/// `textconv`.
const PASS_SHAPE: [&str; 4] = [
    "--unified=0",
    "--no-color",
    "--no-ext-diff",
    "--no-textconv",
];

/// The patch id of the change from `base` to `head`, in the repo at
/// `repo`, which stays the same when a rebase moves the change without
/// changing it. The diff carries no lines of context: with git's three, a
/// rebase over a commit that edits only the lines beside the change gave
/// it a new id, as happened to #2504 in a busy words.json, so its earlier
/// run stopped counting. What main moved in the change's files is caught
/// by the files it shares, not by the id.
pub fn patch_id(repo: &Path, base: &str, head: &str) -> Option<String> {
    // Verbatim ids are stable ones too; git takes only one of the two.
    patch_of(repo, (base, head), &PASS_SHAPE, "--verbatim", &[])
}

/// Whether the change `candidate` holds, cut from `base`, is the one
/// `head` holds, cut from `branched`, in the repo at `repo`: brought
/// onto `branched` it makes `head`'s own tree, file for file. A rebase
/// and main taken in leave that so, as a squash or a reworded commit
/// does where its subject still finds the commit that passed
/// (`candidates.rs`). An amend doesn't, whatever its patch id says: on
/// 8 December a round found that a head amended to move its own lines
/// within a file, with no line of context in the id's diff to place
/// them, was read as the commit its gate passed. Where the two don't
/// merge without a hand they are told apart, as they are where git
/// can't say, which is said: either costs a gate and never a merge
/// unread. The merge names its base, as `git merge-tree` has taken one
/// since 2.40: the one the candidate's id was cut from, where git's own
/// choice would take a head cut from an older main for another change.
pub fn same_tree(
    repo: &Path,
    (base, candidate): (&str, &str),
    (branched, head): (&str, &str),
) -> bool {
    asked_tree(repo, (base, candidate), (branched, head)).unwrap_or_else(|why| {
        eprintln!("merge-net: {}", unsaid(candidate, head, &why));
        false
    })
}

/// What is said where git couldn't say or made no plain merge, for `why`,
/// whether `head` holds `candidate`'s change. What stood there is a pass in one caller
/// and an answer from `needs` in another, so the line names neither
/// and says what is lost either way: the head stands on its own.
fn unsaid(candidate: &str, head: &str, why: &str) -> String {
    format!(
        "merge-net couldn't tell whether {} holds the change at {}, so nothing that stood \
         at {} is carried to it, and what {} lacks is run or asked at it again: {}",
        short(head),
        short(candidate),
        short(candidate),
        short(head),
        crate::ready::plainly(why)
    )
}

/// As [`same_tree`], or why git couldn't say. A head is its own
/// change whatever git can say of a merge, so none is asked of it: a
/// head behind main speaks for itself first, and a git that can't
/// merge would cost it its own run.
pub fn asked_tree(
    repo: &Path,
    (base, candidate): (&str, &str),
    (branched, head): (&str, &str),
) -> Result<bool, String> {
    if candidate == head {
        return Ok(true);
    }
    let from = format!("--merge-base={base}");
    let merged = plain(repo)?
        .args(["merge-tree", "--write-tree", &from, candidate, branched])
        .output()
        .map_err(|error| format!("running git: {error}"))?;
    let lands = match merged.status.code() {
        Some(0) => String::from_utf8_lossy(&merged.stdout)
            .lines()
            .next()
            .unwrap_or_default()
            .to_owned(),
        // A clash: the tree it wrote holds the markers.
        Some(1) => return Ok(false),
        _ => {
            let said = String::from_utf8_lossy(&merged.stderr).trim().to_owned();
            return Err(if said.is_empty() {
                format!("git merge-tree ended as {} and said nothing", merged.status)
            } else {
                said
            });
        }
    };
    let holds = crate::git_at(
        repo,
        &["rev-parse", "--verify", &format!("{head}^{{tree}}")],
    )?;
    Ok(!lands.is_empty() && lands == holds)
}

/// Whether what stood at `candidate` is carried to `head`, each cut
/// from its own base on `main`, in the repo at `repo` ([`same_tree`]).
/// Where git can't say, it isn't, which is said.
pub fn carried(repo: &Path, main: &str, candidate: &str, head: &str) -> bool {
    asked_carried(repo, main, candidate, head).unwrap_or_else(|why| {
        eprintln!("merge-net: {}", unsaid(candidate, head, &why));
        false
    })
}

/// As [`carried`], or why git couldn't say. A head carries its own
/// whatever git can say of a base: until 8 December one whose base on
/// main git couldn't give lost what stood at the head itself, and
/// nothing was said of why.
fn asked_carried(repo: &Path, main: &str, candidate: &str, head: &str) -> Result<bool, String> {
    if candidate == head {
        return Ok(true);
    }
    let base_on = |commit: &str| crate::git_at(repo, &["merge-base", main, commit]);
    let (base, branched) = (base_on(candidate)?, base_on(head)?);
    asked_tree(repo, (&base, candidate), (&branched, head))
}

/// The id `git patch-id` gives, taken `kind`, of the diff from `base` to
/// `head` with `options`, over the `paths` named, or every path when none
/// are.
pub fn patch_of(
    repo: &Path,
    (base, head): (&str, &str),
    options: &[&str],
    kind: &str,
    paths: &[&str],
) -> Option<String> {
    let diff = git()
        .arg("-C")
        .arg(repo)
        .arg("diff")
        .args(options)
        .args([base, head, "--"])
        .args(paths)
        .output()
        .ok()
        .filter(|ran| ran.status.success())?
        .stdout;
    let mut id = git()
        .arg("-C")
        .arg(repo)
        .args(["patch-id", kind])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .ok()?;
    {
        use std::io::Write;
        id.stdin.take()?.write_all(&diff).ok()?;
    }
    let said = id.wait_with_output().ok()?;
    String::from_utf8_lossy(&said.stdout)
        .split_whitespace()
        .next()
        .map(str::to_owned)
}

/// Whether `word`, which a case hands to git, holds `HEAD` in other
/// letters, alone or as a part between a ref's marks, as
/// `refs/heads/head`, `main:head` and `branch.head.merge` do. A disk
/// that folds case reads a branch named so as `HEAD` itself, and git
/// then calls `HEAD` ambiguous, which no run on Linux shows. A name
/// joined to an option's letter, as `-bhead`, isn't seen.
#[cfg(test)]
pub fn folds_to_head(word: &str) -> bool {
    word.split(['/', ':', '.', '=', '~', '^', '@'])
        .any(|part| part.eq_ignore_ascii_case("HEAD") && part != "HEAD")
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::tests::{commit, git_in, scratch};

    #[test]
    fn a_word_that_is_head_in_other_letters_is_told_from_head_and_from_words_like_it() {
        let folded = [
            "head",
            "Head",
            "refs/heads/head",
            "main:head",
            "--branch=head",
            "branch.head.mergeOptions",
            "head~1",
            "main..hEAD",
            "head@{1}",
        ];
        let kept = [
            "HEAD",
            "HEAD~1",
            "refs/remotes/origin/HEAD",
            "topic",
            "ahead",
            "heads",
            "the head moved",
        ];
        let wrong: Vec<&str> = folded
            .into_iter()
            .filter(|word| !folds_to_head(word))
            .chain(kept.into_iter().filter(|word| folds_to_head(word)))
            .collect();
        assert!(
            wrong.is_empty(),
            "a word that names HEAD in other letters passed, or one that doesn't was \
             refused: {wrong:?}"
        );
    }

    #[test]
    fn a_checkouts_git_folder_is_named_from_the_root_or_nothing_is_started_on_it() {
        // A name that isn't from the root is read from the folder git is
        // sent to, the checkout, where a commit can make the folder it names.
        let whole = own(Path::new("state/core"));
        let unnamed = named(Path::new("state/core"), |_| {
            Err(std::io::Error::other("no folder to name it from"))
        });
        let started = [
            kept(Path::new("state/core")).map(|_| ()),
            beside("changed-checks", Path::new("state/core"), Path::new("cut")).map(|_| ()),
        ];
        assert!(
            whole
                .as_deref()
                .is_ok_and(|own| own.is_absolute() && own.ends_with("state/core/.git")),
            "a checkout named from the folder this runs in has its git folder named from \
             there too: {whole:?}"
        );
        assert_eq!(
            unnamed,
            Err(
                "state/core/.git can't be named from the root, so nothing is started on it: \
                 no folder to name it from"
                    .to_owned()
            ),
            "a git folder that can't be named from the root is named as it stands, which \
             git reads from inside the checkout"
        );
        assert_eq!(
            started,
            [Ok(()), Ok(())],
            "git or a program beside it isn't started on a checkout whose git folder is named"
        );
    }

    #[test]
    fn git_is_asked_without_the_diff_options_of_its_askers_environment() {
        let cleared = git()
            .get_envs()
            .any(|(name, value)| name == "GIT_DIFF_OPTS" && value.is_none());
        assert!(
            cleared,
            "git is started with whatever GIT_DIFF_OPTS its asker has, which gives a \
             diff lines of context over the count asked for"
        );
    }

    #[test]
    fn git_heeds_what_a_path_says_of_its_own_kind_whatever_its_askers_environment_says() {
        let heeded = git()
            .get_envs()
            .any(|(name, value)| name == "GIT_LITERAL_PATHSPECS" && value == Some("0".as_ref()));
        assert!(
            heeded,
            "git is started with whatever GIT_LITERAL_PATHSPECS its asker has, under which \
             a path asked by a pattern finds no file and one asked as written is refused"
        );
    }

    #[test]
    fn a_change_has_one_id_wherever_in_the_tree_it_is_asked_of_whatever_diff_relative_says() {
        let repo = scratch("gits");
        for folder in ["a", "b"] {
            fs::create_dir_all(repo.join(folder)).unwrap();
        }
        git_in(&repo, &["config", "diff.relative", "true"]);
        let commit = |words: [&str; 2]| {
            fs::write(repo.join("a/x"), words[0]).unwrap();
            fs::write(repo.join("b/y"), words[1]).unwrap();
            git_in(&repo, &["add", "-A"]);
            git_in(&repo, &["commit", "-qm", "moved"]);
            git_in(&repo, &["rev-parse", "HEAD"])
        };
        let base = commit(["a's\n", "b's\n"]);
        let one = commit(["one's\n", "moved\n"]);
        git_in(&repo, &["checkout", "-q", "--detach", &base]);
        let other = commit(["another's\n", "moved\n"]);
        let below = repo.join("b");
        let ids = [
            patch_id(&repo, &base, &one),
            patch_id(&below, &base, &one),
            patch_id(&below, &base, &other),
        ];
        let commits = std::slice::from_ref(&one);
        let changed = |from: &Path| crate::logged(from, commits, &["--format=", "--name-only"]);
        let names = [changed(&repo), changed(&below)];
        fs::remove_dir_all(&repo).unwrap();
        assert!(
            ids.iter().all(Option::is_some) && ids[0] == ids[1] && ids[1] != ids[2],
            "a change's id asked below the top isn't the one asked at the top, or two \
             changes alike under that folder alone have one id: {ids:?}"
        );
        assert!(
            names[0]
                .as_deref()
                .is_some_and(|names| names.contains("a/x"))
                && names[0] == names[1],
            "the files a commit changed aren't named from the top where they are asked \
             for below it: {names:?}"
        );
    }

    #[test]
    fn a_change_rebased_over_an_edit_beside_it_keeps_its_id_and_one_of_whitespace_is_another() {
        let repo = scratch("patch");
        fs::write(repo.join("w"), "a\nb\nc\nd\ne\n").unwrap();
        git_in(&repo, &["add", "w"]);
        git_in(&repo, &["commit", "-qm", "w"]);
        let base = git_in(&repo, &["rev-parse", "HEAD"]);
        let change = commit(&repo, "a\nb\nC\nd\ne\n");
        git_in(&repo, &["checkout", "-q", &base]);
        let spaced = commit(&repo, "a\nb\n  C\nd\ne\n");
        git_in(&repo, &["checkout", "-q", &base]);
        let moved = commit(&repo, "a\nB\nc\nd\ne\n");
        let rebased = commit(&repo, "a\nB\nC\nd\ne\n");
        let other = commit(&repo, "a\nB\nc\nD\ne\n");
        let id = patch_id(&repo, &base, &change);
        let ids = [
            patch_id(&repo, &moved, &rebased),
            patch_id(&repo, &rebased, &other),
            patch_id(&repo, &base, &spaced),
        ];
        fs::remove_dir_all(&repo).unwrap();
        assert!(
            id.is_some() && ids.iter().all(Option::is_some),
            "git gave a change no id: {id:?}, {ids:?}"
        );
        assert_eq!(
            id, ids[0],
            "main's edit beside the change leaves it the same change"
        );
        assert_ne!(id, ids[1], "a change of other lines is another change");
        assert_ne!(
            id, ids[2],
            "a change that differs by whitespace alone is another change"
        );
    }

    #[test]
    fn a_change_is_told_by_its_own_bytes_whatever_filter_its_asker_reads_diffs_through() {
        // The filter shows a file as its count of lines, so two files
        // of as many lines read alike through it.
        let repo = scratch("textconv");
        git_in(&repo, &["config", "diff.count.textconv", "wc -l <"]);
        fs::create_dir_all(repo.join(".git/info")).unwrap();
        fs::write(repo.join(".git/info/attributes"), "* diff=count\n").unwrap();
        fs::write(repo.join("w"), "a\n").unwrap();
        git_in(&repo, &["add", "w"]);
        git_in(&repo, &["commit", "-qm", "w"]);
        let base = git_in(&repo, &["rev-parse", "HEAD"]);
        let one = commit(&repo, "a\none\n");
        git_in(&repo, &["checkout", "-q", &base]);
        let other = commit(&repo, "a\nother\n");
        let ids = [patch_id(&repo, &base, &one), patch_id(&repo, &base, &other)];
        fs::remove_dir_all(&repo).unwrap();
        assert!(
            ids[0].is_some() && ids[1].is_some() && ids[0] != ids[1],
            "two changes a filter of the asker's shows alike have one id, or none: {ids:?}"
        );
    }

    #[test]
    fn a_change_has_the_id_it_had_whatever_colour_or_outside_diff_its_asker_sets() {
        let repo = scratch("shaped");
        fs::write(repo.join("w"), "a\n").unwrap();
        git_in(&repo, &["add", "w"]);
        git_in(&repo, &["commit", "-qm", "w"]);
        let base = git_in(&repo, &["rev-parse", "HEAD"]);
        let change = commit(&repo, "a\none\n");
        let plain = patch_id(&repo, &base, &change);
        git_in(&repo, &["config", "color.ui", "always"]);
        let coloured = patch_id(&repo, &base, &change);
        git_in(&repo, &["config", "--unset", "color.ui"]);
        // An outside diff that prints nothing of the change.
        git_in(&repo, &["config", "diff.external", "true"]);
        let outside = patch_id(&repo, &base, &change);
        fs::remove_dir_all(&repo).unwrap();
        assert!(
            plain.is_some() && plain == coloured && plain == outside,
            "a change's id turns on its asker's colour or outside diff: plainly \
             {plain:?}, coloured {coloured:?}, through an outside diff {outside:?}"
        );
    }

    #[test]
    fn a_change_is_the_same_where_it_makes_the_same_tree_and_an_amend_of_its_lines_is_another() {
        let repo = scratch("same-tree");
        let lines = |lines: &str| lines.replace(' ', "\n") + "\n";
        fs::write(repo.join("w"), lines("a b c d e f g")).unwrap();
        fs::write(repo.join("v"), "v\n").unwrap();
        git_in(&repo, &["add", "."]);
        git_in(&repo, &["commit", "-qm", "w"]);
        let base = git_in(&repo, &["rev-parse", "HEAD"]);
        let gated = commit(&repo, &lines("a b x c d e f g"));
        // Amended on the same base: the line it adds, two lines on.
        git_in(&repo, &["checkout", "-q", &base]);
        let amended = commit(&repo, &lines("a b c d x e f g"));
        // Main moves another file and a far line; the change rebased
        // over it, the same with a line more, and main taken in by a
        // merge.
        git_in(&repo, &["checkout", "-q", &base]);
        fs::write(repo.join("v"), "main's\n").unwrap();
        let main = commit(&repo, &lines("a b c d e f G"));
        let rebased = commit(&repo, &lines("a b x c d e f G"));
        let edited = commit(&repo, &lines("a b x c d e f G h"));
        git_in(&repo, &["checkout", "-q", &gated]);
        git_in(&repo, &["merge", "-q", "--no-ff", "-m", "w", &main]);
        let taken_in = git_in(&repo, &["rev-parse", "HEAD"]);
        // A main that adds a line where the change does, and the
        // change mended by hand to sit on it.
        git_in(&repo, &["checkout", "-q", &base]);
        let clashing = commit(&repo, &lines("a b z c d e f g"));
        let mended = commit(&repo, &lines("a b z x c d e f g"));
        let same = |from: (&str, &str), to: (&str, &str)| same_tree(&repo, from, to);
        let came = [
            same((&base, &gated), (&base, &gated)),
            same((&base, &gated), (&main, &rebased)),
            same((&base, &gated), (&main, &taken_in)),
            // Cut from an older main than the commit that passed.
            same((&main, &rebased), (&base, &gated)),
            same((&base, &gated), (&base, &amended)),
            same((&base, &gated), (&main, &edited)),
            same((&base, &gated), (&clashing, &mended)),
            same((&base, &gated), (&base, "no-such-commit")),
        ];
        let asked = |from: (&str, &str), to: (&str, &str)| {
            asked_tree(&repo, from, to).map_err(|why| why.contains("no-such-commit"))
        };
        let said = [
            asked((&base, &gated), (&clashing, &mended)),
            asked((&base, &gated), (&base, "no-such-commit")),
            asked((&base, &gated), ("no-such-commit", &rebased)),
            asked(("no-such-base", &gated), ("no-such-base", &gated)),
        ];
        let carries = [
            carried(&repo, &main, &gated, &rebased),
            carried(&repo, &main, &gated, &amended),
            carried(&repo, "no-such-main", &gated, &rebased),
            carried(&repo, "no-such-main", &rebased, &rebased),
        ];
        let unbased = asked_carried(&repo, "no-such-main", &gated, &rebased)
            .map_err(|why| why.contains("no-such-main"));
        let ids = [
            patch_id(&repo, &base, &gated),
            patch_id(&repo, &base, &amended),
        ];
        fs::remove_dir_all(&repo).unwrap();
        assert!(
            ids[0].is_some() && ids[0] == ids[1],
            "the case no longer shows what an id of lines can't tell apart: {ids:?}"
        );
        assert_eq!(
            came,
            [true, true, true, true, false, false, false, false],
            "a commit isn't its own change, or its rebase over main, main taken in or \
             the same cut from an older main isn't; or an amend that moved its lines, \
             a rebase with a line more, one mended by hand over a clash, or a commit \
             git can't read is"
        );
        assert_eq!(
            said,
            [Ok(false), Err(true), Err(true), Ok(true)],
            "a clash isn't told apart as another change with nothing said, a head or a \
             base git can't read isn't said with the name git couldn't read, or a head \
             is asked of git whether it is its own change"
        );
        assert_eq!(
            carries,
            [true, false, false, true],
            "a pass isn't carried to a rebase by each one's own base on main, or is \
             carried to an amend or where git can't give the bases, or a head doesn't \
             carry its own where git can't"
        );
        assert_eq!(
            unbased,
            Err(true),
            "a base git couldn't give wasn't said with the name git couldn't read"
        );
    }

    // Councils 000054, F24, and 000058, F4: a pass is carried where
    // the plain merge of the change and its new base makes the
    // head's tree. Each head here is the tree the asker's own git
    // makes or refuses of the two, so each row turns on one word of
    // [`plain`]; its word on line ends is held where a tree is weighed.
    #[test]
    fn a_pass_is_carried_by_the_plain_merge_whatever_the_tree_or_its_asker_says() {
        let repo = scratch("plain-merge");
        let lines = |lines: &str| lines.replace(' ', "\n") + "\n";
        let put = |file: &str, text: &str| {
            fs::create_dir_all(repo.join(file).parent().unwrap()).unwrap();
            fs::write(repo.join(file), text).unwrap();
            git_in(&repo, &["add", "-A"]);
            git_in(&repo, &["commit", "-qm", file]);
            git_in(&repo, &["rev-parse", "HEAD"])
        };
        put(".gitattributes", "u.txt merge=union\nb.txt -merge\n");
        put("u.txt", &lines("a b c d e f g"));
        put("b.txt", &lines("a b c d e f g"));
        put("d/one", "one\n");
        let base = put("d/two", "two\n");
        git_in(&repo, &["config", "merge.directoryRenames", "true"]);
        // A change and main's move beside it, each cut from the base.
        let pair = |file: &str, change: &str, beside: &str| {
            git_in(&repo, &["checkout", "-q", &base]);
            let gated = put(file, change);
            git_in(&repo, &["checkout", "-q", &base]);
            (gated, put(file, beside))
        };
        let from = format!("--merge-base={base}");
        // The head the asker's own git makes of a pair, on main.
        let made = |gated: &str, main: &str| {
            let tree = git_in(&repo, &["merge-tree", "--write-tree", &from, gated, main]);
            git_in(&repo, &["commit-tree", &tree, "-p", main, "-m", "w"])
        };
        let asked = |gated: &str, (main, head): (&str, &str)| {
            asked_tree(&repo, (&base, gated), (main, head))
        };
        let (gated, main) = pair(
            "u.txt",
            &lines("a b x c d e f g"),
            &lines("a b z c d e f g"),
        );
        let union = asked(&gated, (&main, &made(&gated, &main)));
        // A file marked to merge by no line: the asker's git refuses
        // the two, and the head is made by hand.
        let (gated, main) = pair("b.txt", &lines("a b x c d e f g"), &lines("a b c d e f G"));
        let refused = git()
            .arg("-C")
            .arg(&repo)
            .args(["merge-tree", "--write-tree", &from, &gated, &main])
            .output()
            .unwrap()
            .status
            .code();
        let by_hand = put("b.txt", &lines("a b x c d e f G"));
        let unmerged = asked(&gated, (&main, &by_hand));
        // A file added in a folder main renamed, which the asker's
        // git is set to carry along.
        git_in(&repo, &["checkout", "-q", &base]);
        let gated = put("d/new", "new\n");
        git_in(&repo, &["checkout", "-q", &base]);
        git_in(&repo, &["mv", "d", "e"]);
        let main = commit(&repo, "main renames the folder");
        let renamed = asked(&gated, (&main, &made(&gated, &main)));
        // Council 000061, F8: a file the change takes away and main
        // renames, under an asker whose git follows no rename and so
        // makes a tree of the two.
        git_in(&repo, &["config", "merge.renames", "false"]);
        let gone = |how: &[&str]| {
            git_in(&repo, &["checkout", "-q", &base]);
            git_in(&repo, how);
            commit(&repo, "one goes")
        };
        let gated = gone(&["rm", "-q", "d/one"]);
        let main = gone(&["mv", "d/one", "d/uno"]);
        let unfollowed = asked(&gated, (&main, &made(&gated, &main)));
        // F10: the machine's list is read from a path built into
        // git, so no row can show it unheeded: the word is held.
        let unlisted = plain(&repo)
            .unwrap()
            .get_envs()
            .any(|(name, set)| name == "GIT_ATTR_NOSYSTEM" && set == Some("1".as_ref()));
        fs::remove_dir_all(&repo).unwrap();
        assert_eq!(
            refused,
            Some(1),
            "the asker's own git merges a file marked `-merge`, so the case shows nothing"
        );
        assert_eq!(
            [union, unmerged, renamed, unfollowed, Ok(unlisted)],
            [Ok(false), Ok(true), Ok(false), Ok(false), Ok(true)],
            "a pass was carried to a head only a union of lines, a folder's rename \
             followed or a rename not followed makes, which the host's merge refuses, \
             wasn't carried to one the host merges by lines for a mark of the tree's \
             that it doesn't heed, or git is left to read the machine's attributes"
        );
    }

    #[test]
    fn a_git_that_cant_say_is_said_with_what_is_lost_and_its_words_on_one_line() {
        assert_eq!(
            unsaid(&"a".repeat(40), &"b".repeat(40), "fatal: bad\nobject"),
            "merge-net couldn't tell whether bbbbbbbbbbbb holds the change at aaaaaaaaaaaa, \
             so nothing that stood at aaaaaaaaaaaa is carried to it, and what bbbbbbbbbbbb \
             lacks is run or asked at it again: fatal: bad object",
            "a git that couldn't say whether a head holds an earlier change wasn't said \
             with both commits, what is lost and git's words made one line"
        );
    }
}
