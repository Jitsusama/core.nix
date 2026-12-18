//! A head merges with each of its commits under the one address main's
//! own bear.
//!
//! This repository is public and names no employer, which
//! `stands-alone` holds of its files and of nothing else. On 12
//! December 2026, of the last 200 commits under main that were not
//! merges, 21 bore an address at an employer's domain as author and
//! committer, the newest that morning, from the writers of five
//! folders, and nothing had refused one. GitHub merges a head's
//! commits as they are written and nothing after the merge reads them,
//! so they are read here, where a writer's head asks to merge. A head
//! the net lands itself, a quarantine's, asks nothing here and is
//! read by nothing, and neither is the merge `ready` makes when it
//! takes main into a head, until that head is asked of again.
//!
//! Main's own address is the one that stands in most of the author's
//! and committer's fields of the last 200 commits under origin's main
//! that are not merges, read at each ask and written nowhere: no
//! address stands in a file, nor in a line `ready` says. Fewer than 20
//! such commits, or no one address in more than half of their fields,
//! is said as unable to tell and refused on no guess. The rule is the
//! one mycelium's writers hold their own folder's heads to, asked
//! here of every head.
//!
//! A head that brings no commit past main is told so by a count of
//! its commits, not by its addresses reading empty, and a commit that
//! bears no address is refused as one bearing another.
//!
//! What is written on main stays written. A head refused has its
//! commits written again under main's address, and the refusal names
//! the call that does it: exporting the four names alone mends half,
//! since a rebase or an amend keeps the author's field as written.
//! That leaves the head's tree as it was, so the pass changed-checks
//! gave its earlier commits is carried to it (`earlier/same.rs`). Its
//! VM tests and its writers' gate are held to a commit's own name and
//! are owed again, which the refusal says.
//!
//! A merge bears the address of whoever made it. A host asked to bring
//! a branch up from its base makes one under its own address as
//! committer, and a head so brought up was refused and told to export
//! four names its own commits bore already. Where the merges among a
//! head's commits are the only ones at fault, the refusal says so and
//! names the two ways out: its other commits written again onto main,
//! which leaves each merge out, or the merge made again in the head's
//! own checkout.

use crate::state::short;

/// How many of main's commits are read for its address.
const READ: usize = 200;

/// The fewest commits that tell which address main bears.
const FEWEST: usize = 20;

/// The call that counts main's addresses, its first line main's own.
const COUNTS: &str = "git log --no-merges -200 --format='%ae%n%ce' origin/main | sort | uniq -c \
                      | sort -rn";

/// Why main's own address can't be told from the fields read.
#[derive(Debug, PartialEq, Eq)]
pub enum Untold {
    /// So many commits that are not merges stand under main, too few.
    Few(usize),
    /// No one address stands in more than half of the fields of so
    /// many commits.
    Split(usize),
}

/// The address most of `fields` bear, each an author's or a
/// committer's of one of main's last commits that are not merges,
/// where one stands in more than half of them.
pub fn mains_own<'a>(fields: &[&'a str]) -> Result<&'a str, Untold> {
    let commits = fields.len() / 2;
    if commits < FEWEST {
        return Err(Untold::Few(commits));
    }
    let mut sorted = fields.to_vec();
    sorted.sort_unstable();
    let most = sorted
        .chunk_by(|one, next| one == next)
        .max_by_key(|same| same.len())
        .filter(|same| same.len() * 2 > fields.len() && !same[0].is_empty());
    most.map(|same| same[0]).ok_or(Untold::Split(commits))
}

/// How many of the author's and committer's `fields` of the `brought`
/// commits a head brings past main bear another address than main's
/// `own`, or none: a field git said nothing for is another, and so is
/// each the fields fall short of two a commit by.
pub fn others(brought: usize, fields: &[&str], own: &str) -> usize {
    let another = fields.iter().filter(|&&field| field != own).count();
    another + (brought * 2).saturating_sub(fields.len())
}

/// The call that names each commit's address, of `commit` past `main`.
fn names(commit: &str, main: &str) -> String {
    format!(
        "git log --format='%h %ae %ce' {}..{}",
        short(main),
        short(commit)
    )
}

/// What a head is told where main's address can't be told.
fn untold(why: &Untold) -> String {
    let counted = match why {
        Untold::Few(commits) => format!(
            "{commits} commits that are not merges stand under origin's main, and it takes \
             {FEWEST} to tell"
        ),
        Untold::Split(commits) => format!(
            "of the last {commits} commits under origin's main that are not merges, no one \
             address stands in more than half of the author's and committer's fields"
        ),
    };
    format!(
        "ready can't tell which address main bears: {counted}; nothing is passed on a guess: \
         `{COUNTS}` counts what stands, and whoever keeps main's merge rules says which \
         address a head is written under"
    )
}

/// The call that writes a head's commits again under the names its
/// shell exports, each with its tree as it was: a rebase alone keeps
/// each author's field, and one onto main would move the tree.
const AGAIN: &str = "git rebase --exec 'git commit --amend --no-edit --reset-author' \
                     \"$(git merge-base origin/main HEAD)\"";

/// What a head is told whose commits bear another address than main's
/// own, in `fields` fields of its `commits` commits. No address is
/// said.
fn another(commit: &str, main: &str, fields: usize, commits: usize) -> String {
    format!(
        "the commits {} brings past main, {commits} of them, bear in {fields} of their \
         author's and committer's fields another address than main's own, or none: main's \
         own is the one most of the last {READ} commits under origin's main that are not \
         merges bear; `{}` names each commit's, and `{COUNTS}` counts main's, its first \
         line the one main bears; write the head's commits again under that one: in one \
         shell export GIT_AUTHOR_NAME, GIT_AUTHOR_EMAIL, GIT_COMMITTER_NAME and \
         GIT_COMMITTER_EMAIL as main's commits have them, and there `{AGAIN}` writes each \
         again with its tree as it was, where a rebase or an amend alone keeps the \
         author's; push, and ask again: the pass changed-checks gave is carried to a head \
         whose tree is as it was, and the VM tests and the writers' gate it owes, each \
         held to a commit's own name, are owed again at the new one",
        short(commit),
        names(commit, main)
    )
}

/// What a head is told where only the merges among its `commits`
/// commits, `merges` of them, bear another address than main's own, in
/// `fields` fields. No address is said.
fn merged(commit: &str, main: &str, fields: usize, (commits, merges): (usize, usize)) -> String {
    format!(
        "the commits {} brings past main, {commits} of them, bear in {fields} of their \
         author's and committer's fields another address than main's own, or none, each in \
         a merge among them, {merges} of them: a merge bears the address of whoever made \
         it, and one a host makes when asked to bring a branch up from its base bears the \
         host's; main's own is the one most of the last {READ} commits under origin's main \
         that are not merges bear, and `{}` names each commit's; write the head with no \
         such merge, in its own checkout: `git rebase origin/main` writes its other \
         commits again onto origin's main and leaves each merge out, or, where the merge \
         is its last commit, `git reset --hard HEAD^` and then `git merge origin/main` \
         make that merge again under the address the checkout's own commits bear; push, \
         and ask again: the pass changed-checks gave is carried to a head whose tree is as \
         it was, and the VM tests and the writers' gate it owes, each held to a commit's \
         own name, are owed again at the new one",
        short(commit),
        names(commit, main)
    )
}

/// Whether `commit`'s commits past `main` let it merge, by what git
/// reads: `brought`, how many they are; `fields`, their author's and
/// committer's addresses, a line each, and then those of the merges
/// among them alone; `mains`, those of main's last commits that are
/// not merges. What is told of a head that may, and the refusal of one
/// that may not.
pub fn judged(
    (commit, main): (&str, &str),
    brought: usize,
    (fields, merges): (&str, &str),
    mains: &str,
) -> Result<String, String> {
    if brought == 0 {
        return Ok(format!(
            "{} brings no commit past main, so it bears no address to judge",
            short(commit)
        ));
    }
    let mains: Vec<&str> = mains.lines().collect();
    let own = mains_own(&mains).map_err(|why| untold(&why))?;
    let fields: Vec<&str> = fields.lines().collect();
    let merges: Vec<&str> = merges.lines().collect();
    // Every field at fault lies in a merge where the merges hold as
    // many of them as the head's commits do in all.
    let in_merges = others(0, &merges, own);
    match (others(brought, &fields, own), brought) {
        (0, 1) => Ok(format!(
            "the one commit {} brings bears the address main does",
            short(commit)
        )),
        (0, commits) => Ok(format!(
            "the {commits} commits {} brings bear the one address main does",
            short(commit)
        )),
        (fields, commits) if fields == in_merges => Err(merged(
            commit,
            main,
            fields,
            (commits, merges.len().div_ceil(2)),
        )),
        (fields, commits) => Err(another(commit, main, fields, commits)),
    }
}

/// What git says here of `arguments`, or that it couldn't read what
/// `of` names, with the call that says it again.
fn read(arguments: &[&str], of: &str) -> Result<String, String> {
    crate::git(arguments).map_err(|error| {
        format!(
            "git couldn't read {of}, so nothing reads what address they bear: {error}; \
             `git {}` says it again",
            arguments.join(" ")
        )
    })
}

/// [`judged`], of what git reads in this checkout.
pub fn here(commit: &str, main: &str) -> Result<String, String> {
    let past = format!("{main}..{commit}");
    let of_head = format!("the commits of {} past main", short(commit));
    let brought = read(&["rev-list", "--count", &past], &of_head)?
        .parse::<usize>()
        .map_err(|error| format!("git's count of {of_head} is no number: {error}"))?;
    let format = "--format=%ae%n%ce";
    let fields = read(&["log", "--no-show-signature", format, &past], &of_head)?;
    let merges = read(
        &["log", "--no-show-signature", "--merges", format, &past],
        &of_head,
    )?;
    let mains = read(
        &[
            "log",
            "--no-show-signature",
            "--no-merges",
            &format!("-{READ}"),
            format,
            main,
        ],
        "the last commits under origin's main",
    )?;
    judged((commit, main), brought, (&fields, &merges), &mains)
}

#[cfg(test)]
mod tests;
