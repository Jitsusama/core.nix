//! A head main has moved past merges on the harness's gate passed at
//! what git makes of a main and the head, the join, with nothing
//! pushed by its writer.
//!
//! The gate runs a head's folder as it stands, so a head behind a
//! main that moved a path of `harness/` the head moved too had no
//! road but to be made again on main by its writer and gated whole
//! again, for a join git makes with no conflict. On 16 December about
//! 22 heads ready to land were spent so in one hour, each by a landing
//! on a path it shared.
//!
//! A kept run told `MAIN_SHA` (`harness/scripts/hgate-run.sh`) makes
//! that join itself: a commit of the tree git makes of the main named
//! and the head, the main its first parent and the head its second,
//! by a recipe that gives the commit the same name wherever it is
//! made of the same three. It runs main's gate whole at that commit
//! against that main, and at an end of 0 leaves `join.txt` beside the
//! pass: `main SHA`, `head SHA`, `tree SHA`, three lines and no more.
//!
//! Where the folder `HARNESS_GATE_OUT` names holds that file, the
//! head's pass is read at the join in the head's place. The file is
//! held to git here first: the head it names is the one asked about;
//! the main is one of origin's main's first parents that doesn't hold
//! the head; the tree is what git makes of the two by the run's own
//! words, held here to merge text by lines and nothing anew
//! ([`evenly`]); and what git makes of origin's main and the join is, tree
//! for tree, what it makes of origin's main and the head, so what
//! lands when the head merges is what the join's runs judged. The
//! commit is then made here by the run's recipe, and everything the
//! harness's gate asks of a head is asked of it: its pass, whose log
//! names the main the join names as its base, and, where origin's
//! main has moved `harness/` since that main, a merged run of the
//! join's own (`merged.rs`), which a kept run told `MERGED=1` and
//! that main as `MAIN_SHA` leaves. A refusal is worded for the head
//! and names no command at the join's commit, which is on no branch.
//!
//! Every other thing `ready` asks stays at the head, which no push
//! moved, so the changed checks built there stand.
//!
//! Nothing signs the file, as nothing signs the log beside it: it
//! keeps a writer from forgetting the gate, not from writing both by
//! hand. What it can't do is name another tree than git makes.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use super::owed;
use crate::state::short;

/// The file a gate's run at a join leaves beside its pass.
pub(super) const FILE: &str = "join.txt";

/// What the join's commit says, as the run that made it wrote it.
const SAID: &str = "what git makes of main and the head";

/// Who made the join's commit and when, by the run's recipe.
const BY: [(&str, &str); 6] = [
    ("GIT_AUTHOR_NAME", "hgate-run"),
    ("GIT_AUTHOR_EMAIL", "hgate-run@localhost"),
    ("GIT_AUTHOR_DATE", "@0 +0000"),
    ("GIT_COMMITTER_NAME", "hgate-run"),
    ("GIT_COMMITTER_EMAIL", "hgate-run@localhost"),
    ("GIT_COMMITTER_DATE", "@0 +0000"),
];

/// The tree that holds nothing, which git reads no attribute from.
const EMPTY: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

/// A join a gate's run was made at.
#[derive(Debug, PartialEq, Eq)]
pub struct Join {
    /// The main the head was joined with, by its whole name.
    pub main: String,
    /// The commit of the join, as the run's recipe names it.
    pub commit: String,
}

impl Join {
    /// What the commit this join's pass is read at is, for `head`.
    fn named(&self, head: &str) -> String {
        format!(
            "{} is the commit of what git makes of main {} and the head {}, by the {FILE} \
             in that folder, held to what git makes of the two here",
            short(&self.commit),
            short(&self.main),
            short(head)
        )
    }

    /// What `head`, judged at this join, is told after `told`.
    pub fn told(&self, head: &str, told: &str) -> String {
        format!("{told}; {}", self.named(head))
    }

    /// What `head`, whose change `moved` what asks for a pass, is
    /// told where this join's has none for `why`: a join is laid
    /// again by its run's word and no push of its writer's, and it is
    /// the head that is asked about again.
    pub fn refused(&self, head: &str, moved: &str, why: &str) -> String {
        format!(
            "{}; {}, so the head isn't made again by its writer for this: a kept run \
             told `MAIN_SHA` origin's main (`harness/scripts/hgate-run.sh`) gates the \
             head joined with it, and the `out` it leaves is asked of the head as \
             before; a run told `MERGED=1` weighs this join only where it is told \
             `MAIN_SHA` {} too",
            owed(head, moved, why),
            self.named(head),
            self.main
        )
    }

    /// Whether the pass's log names `base`, the main this join was
    /// made over, as its base: why not, where it names another.
    pub fn over(&self, base: &str) -> Result<(), String> {
        if base == self.main {
            return Ok(());
        }
        Err(format!(
            "its log names the base {}, and the join was made over main {}",
            short(base),
            short(&self.main)
        ))
    }
}

/// Whether `name` is an object's whole name, as the run writes one.
fn whole(name: &str) -> bool {
    name.len() == 40
        && name
            .bytes()
            .all(|letter| letter.is_ascii_digit() || (b'a'..=b'f').contains(&letter))
}

/// The main, the head and the tree `text` names, where it reads as a
/// gate's run at a join writes it: its three lines and no more, each
/// ended, each name an object's whole one.
pub(super) fn read(text: &str) -> Option<[&str; 3]> {
    let mut lines = text.strip_suffix('\n')?.split('\n');
    let main = lines.next()?.strip_prefix("main ")?;
    let head = lines.next()?.strip_prefix("head ")?;
    let tree = lines.next()?.strip_prefix("tree ")?;
    (lines.next().is_none() && [main, head, tree].into_iter().all(whole))
        .then_some([main, head, tree])
}

/// What the run's own words leave to the config of the repository
/// it is in, held here: the driver a file nothing marks is merged
/// by, and whether a merge makes each file anew by its filters.
const PINNED: [&str; 4] = ["-c", "merge.default=text", "-c", "merge.renormalize=false"];

/// Why no join is made in the repository at `repo`, where none is:
/// no plain merge is made there (`earlier/unpinned.rs`), or whether
/// one is couldn't be read. Where a git asked of the join's word
/// `failed` before this was asked, what it said follows the reason,
/// so neither is thrown away: the repository is mended first, and
/// the word may be at fault all the same (council 000080, H). Where
/// the reason already holds a line of git's own, which follows
/// «failed: » in what a git of the join's said, the two are one
/// cause, as a config git can't read stops both, and it is said once:
/// said again as failing on the join's file, it read as that file's
/// fault (council 000081, Q).
fn unmerged(repo: &Path, failed: Option<&str>) -> Option<Unjoined> {
    let within = |read: &str, git: &str| {
        let own = git.split_once(" failed: ").map_or(git, |(_, said)| said);
        let mut said = own.lines().map(str::trim).filter(|line| !line.is_empty());
        said.any(|line| read.contains(line))
    };
    let with = |read: String| match failed.filter(|&git| !within(&read, git)) {
        None => read,
        Some(git) => format!(
            "{read}; git failed on the {FILE} as well, which is read again with this \
             mended: {git}"
        ),
    };
    match crate::earlier::unpinned::reaching(repo) {
        Ok(None) => None,
        Ok(Some(why)) => Some(Unjoined::Here(with(why))),
        Err(why) => Some(Unjoined::Unread(with(why))),
    }
}

/// Git by the words the join is merged with here: as the run asks it
/// what two commits make ([`as_the_run`]), with two pins the run's
/// words don't hold, handed over only where a plain merge is made in
/// the repository at `repo` ([`unmerged`]). The run leaves both keys
/// to its repository's config, and read from this one's they would
/// start a program of its own: a driver it names for every file, or
/// a file's filter. The run's clone is made anew from no template
/// and read under no config of the account's, so it sets neither,
/// and the pinned merge makes the run's tree. What can still make
/// another is what neither pins: a config git reads here, as where
/// it has git find no renamed file, or another git; the word then
/// names a tree git doesn't make here, and the join is refused,
/// never passed. Until 17 December the keys were read before the
/// merge and a repository that set either was refused; three times a
/// value read otherwise than git reads it let a program by (councils
/// 000074 and 000075), and a merge that never asks the keys has no
/// reading to get wrong. The pin of `text` has git look that driver
/// up among the repository's own, and the words leave its list of
/// attributes read, so a merge by them unasked starts a program of
/// the repository's. The asking is here, as it is where the plain
/// merge is built, and the pinned words are built nowhere else but
/// in the cases, which show what the asking keeps from happening: a
/// later merge by them finds no builder that asks nothing (councils
/// 000078, E, and 000079, E).
fn evenly(repo: &Path) -> Result<std::process::Command, Unjoined> {
    if let Some(none) = unmerged(repo, None) {
        return Err(none);
    }
    let mut git = as_the_run(repo);
    git.args(PINNED);
    Ok(git)
}

/// Git as the run asks it what two commits make: with no config of
/// the account's, no attributes and no replaced object, so the tree
/// is the same wherever it is made.
fn as_the_run(repo: &Path) -> std::process::Command {
    let mut git = crate::gits::git();
    git.env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_NO_REPLACE_OBJECTS", "1")
        .env("GIT_ATTR_NOSYSTEM", "1")
        .env("GIT_ATTR_SOURCE", EMPTY)
        .args(["-c", "core.attributesFile=/dev/null"])
        .arg("-C")
        .arg(repo);
    git
}

/// Why a folder's word of a join gives the head no join.
#[derive(Debug, PartialEq, Eq)]
pub enum Unjoined {
    /// The word is at fault, and how: it is no join of this head's.
    Word(String),
    /// No plain merge is made in the repository, and why
    /// (`earlier/unpinned.rs`): what is taken out is what the reason
    /// names, and the word stays. Nothing is said of the word's own
    /// fault here either, which a git that failed on it may yet show
    /// (councils 000080, H, and 000081, P).
    Here(String),
    /// Whether a plain merge is made in the repository couldn't be
    /// read, and why: the word stays, and what the reason names
    /// mostly stands until it is mended, so that is what the head is
    /// sent to (council 000079, A). Nothing is said of the word's
    /// own fault, which a git that failed on it may yet show
    /// (council 000080, H).
    Unread(String),
    /// The word names another tree than git makes of the two here,
    /// or one where git makes none, and what is known of how that
    /// comes about. Which of the word and the repository is at fault
    /// isn't known, so the head is told what to read first, and the
    /// word is taken out only where that names nothing (council
    /// 000079, C).
    Differs(String),
}

impl Unjoined {
    /// The reason, whatever the kind: it holds what git said and a
    /// path of the repository's, so whoever says it to a terminal
    /// says it through `plainly` (council 000080, M).
    pub fn why(&self) -> &str {
        match self {
            Self::Word(why) | Self::Here(why) | Self::Unread(why) | Self::Differs(why) => why,
        }
    }
}

/// What a word that names another tree than git makes here, or one
/// where git makes none, is told of how that comes about. The run's
/// own clone sets no key the join pins, so the two differ by what
/// neither pins or by the word being no run's (council 000078, C).
/// The command named ([`listing`]) reads every config git reads, a file
/// one includes, a linked tree's own and the asker's environment
/// among them, which a listing of the repository's one file leaves
/// out (council 000079, C), and names the limits of how many renamed
/// files git looks for with the two keys that turn the looking off
/// (council 000080, G) and the key that says where a file added to a
/// renamed folder goes.
fn otherwise() -> String {
    format!(
        "where a run made the tree named, its git isn't this one or a config git reads \
         here has it merge otherwise, as by finding no renamed file or fewer of them, \
         or by placing a file added to a renamed folder otherwise (merge.renames, \
         diff.renames, merge.renameLimit, diff.renameLimit, merge.directoryRenames): \
         {} names each place that sets one, and the join reads all of them but the \
         account's and the machine's (global, system)",
        listing()
    )
}

/// The words of the command a head whose word names what git doesn't
/// make here is sent to, before the keys it asks for ([`KEYS`]).
const READ: [&str; 5] = [
    "git",
    "config",
    "--show-scope",
    "--show-origin",
    "--get-regexp",
];

/// The keys by which a config has git's merge find renamed files
/// otherwise, as git spells them when it lists them, in small
/// letters: `merge.renames`, `merge.renameLimit`,
/// `merge.directoryRenames`, `diff.renames` and `diff.renameLimit`,
/// the five its merge reads beside the two the join pins (git 2.52.0,
/// `merge_recursive_config` in its `merge-ort.c`; `diff.algorithm` is
/// read there only for a merge made for a person, which this isn't).
/// Anchored, so a key no merge reads isn't named as a cause: asked
/// by `rename` alone, `status.renames` was, and the refusal's last
/// step turns on whether anything is named (council 000081, O).
const KEYS: &str = r"^(merge\.(directory)?|diff\.)rename";

/// The command as it is said, its keys in quotes for a shell.
fn listing() -> String {
    format!("{} '{KEYS}'", READ.join(" "))
}

/// What is said where git couldn't hold a join's word to itself in
/// the repository at `repo`, for `why`: a fault of the word, unless
/// no plain merge is made there or whether one is couldn't be read.
/// That is then what the head is told, with what git said after it,
/// as it is where the join's own merge asks, so one repository isn't
/// told two ways by which git of an ask met it first (council
/// 000079, A).
fn unheld(repo: &Path, why: &str) -> Unjoined {
    unmerged(repo, Some(why))
        .unwrap_or_else(|| Unjoined::Word(format!("its {FILE} wasn't held to git here: {why}")))
}

/// The tree git makes of `main` and `head` as a join is made here
/// ([`evenly`]), in the repository at `repo`: none where the two
/// conflict, what git said where it made none at all, and why no
/// plain merge is made here where none is, which is asked before the
/// merge by whoever hands the words over (council 000077, A).
fn made_of(repo: &Path, main: &str, head: &str) -> Result<Option<String>, Unjoined> {
    let failed = |why: &str| {
        let ran = format!("git merge-tree --write-tree {main} {head} failed: {why}");
        unheld(repo, &ran)
    };
    let ran = evenly(repo)?
        .args(["merge-tree", "--write-tree", main, head])
        .output()
        .map_err(|error| failed(&error.to_string()))?;
    let said = String::from_utf8_lossy(&ran.stdout);
    let why = String::from_utf8_lossy(&ran.stderr);
    match (ran.status.code(), said.lines().next()) {
        (Some(0), Some(tree)) if !tree.is_empty() => Ok(Some(tree.to_owned())),
        (Some(1), Some(tree)) if !tree.is_empty() => Ok(None),
        _ => Err(failed(why.trim())),
    }
}

/// The commit of `tree` over `main` and then `head`, made in the
/// repository at `repo` by the run's recipe, so it bears the name the
/// run's did. It merges nothing, so it is made by the run's own words
/// and asks nothing of the repository.
fn commit_of(repo: &Path, tree: &str, main: &str, head: &str) -> Result<String, String> {
    let failed = |why: &str| format!("git commit-tree {tree} -p {main} -p {head} failed: {why}");
    let ran = as_the_run(repo)
        .envs(BY)
        .args(["commit-tree", "--no-gpg-sign", tree])
        .args(["-p", main, "-p", head, "-m", SAID])
        .output()
        .map_err(|error| failed(&error.to_string()))?;
    let named = String::from_utf8_lossy(&ran.stdout).trim().to_owned();
    if ran.status.success() && whole(&named) {
        Ok(named)
    } else {
        Err(failed(String::from_utf8_lossy(&ran.stderr).trim()))
    }
}

/// Whether `main` is one of `tip`'s first parents, or `tip` itself,
/// in the repository at `repo`. Only what `main`'s own parents don't
/// hold is walked, so the walk is as long as main moved since.
fn on_the_line(repo: &Path, main: &str, tip: &str) -> Result<bool, String> {
    let under = format!("{main}^@");
    let line = crate::said_at(repo, &["rev-list", "--first-parent", tip, "--not", &under])?;
    Ok(line.lines().any(|commit| commit == main))
}

/// Whether `main` holds `head` already, in the repository at `repo`:
/// what git said where it answered neither way.
fn holds(repo: &Path, main: &str, head: &str) -> Result<bool, String> {
    let failed = |why: &str| format!("git merge-base --is-ancestor {head} {main} failed: {why}");
    let ran = crate::gits::git()
        .arg("-C")
        .arg(repo)
        .args(["merge-base", "--is-ancestor", head, main])
        .output()
        .map_err(|error| failed(&error.to_string()))?;
    match ran.status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(failed(String::from_utf8_lossy(&ran.stderr).trim())),
    }
}

/// The join the folder `folder` says its gate ran at, for `commit` on
/// origin's `main` in the repository at `repo`: none where the folder
/// holds no such file, and why the file is no join of this head's
/// where git here doesn't hold it to be one, why git here makes
/// another tree than it names, or why no join is made here at all,
/// each said apart by what its head does next ([`Unjoined`]).
pub fn left_in(
    repo: &Path,
    folder: &Path,
    commit: &str,
    main: &str,
) -> Result<Option<Join>, Unjoined> {
    let word = Unjoined::Word;
    let text = match fs::read_to_string(folder.join(FILE)) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(word(format!("its {FILE} wasn't read: {error}"))),
    };
    let Some([joined, head, tree]) = read(&text) else {
        return Err(word(format!(
            "its {FILE} isn't the three lines a gate's run at a join writes, `main SHA`, \
             `head SHA` and `tree SHA`, each a whole name"
        )));
    };
    if head != commit {
        return Err(word(format!(
            "its {FILE} names the head {}, which isn't the one asked about",
            short(head)
        )));
    }
    let apart = |why: String| unheld(repo, &why);
    if !on_the_line(repo, joined, main).map_err(apart)? {
        return Err(word(format!(
            "its {FILE} names the main {}, which is none of origin's main's first parents",
            short(joined)
        )));
    }
    if holds(repo, joined, head).map_err(apart)? {
        return Err(word(format!(
            "its {FILE} names the main {}, which holds the head already",
            short(joined)
        )));
    }
    let how = otherwise();
    match made_of(repo, joined, head)? {
        Some(made) if made == tree => {}
        // Councils 000077, D, and 000078, C: what makes the two
        // differ is said in both arms, since a repository that has
        // git find no renamed file mostly makes no tree at all where
        // the run made one.
        Some(made) => {
            return Err(Unjoined::Differs(format!(
                "its {FILE} names the tree {}, and git makes {} of main {} and the head \
                 here; {how}",
                short(tree),
                short(&made),
                short(joined)
            )));
        }
        None => {
            return Err(Unjoined::Differs(format!(
                "its {FILE} names a tree, and git makes none of main {} and the head here: \
                 the two conflict; {how}",
                short(joined)
            )));
        }
    }
    let commit_made = commit_of(repo, tree, joined, head).map_err(apart)?;
    let lands = |with: &str| crate::ready::which::merge_of(repo, main, with).map_err(apart);
    match (lands(&commit_made)?, lands(head)?) {
        (Some(judged), Some(landing)) if judged == landing => Ok(Some(Join {
            main: joined.to_owned(),
            commit: commit_made,
        })),
        (Some(_), Some(_)) => Err(word(format!(
            "what git makes of origin's main and the join over main {} isn't what it makes \
             of origin's main and the head, so what would land is no tree the join's runs \
             judged: lay the gate again at a join with origin's main",
            short(joined)
        ))),
        _ => Err(word(format!(
            "git makes no one tree of origin's main and the head since main {}, which the \
             join was made over: lay the gate again at a join with origin's main, or make \
             the head again on it where git can't join the two",
            short(joined)
        ))),
    }
}

#[cfg(test)]
#[path = "join_tests.rs"]
mod tests;
