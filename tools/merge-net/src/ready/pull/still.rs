//! A yes GitHub holds, kept where main has since moved only pages.
//!
//! A yes speaks for the main it was weighed at, and a head is asked
//! of again as it merges, at the main that is then (`stands.rs`).
//! Main moves between the two. On 17 December a head of one crate
//! was said yes to and asked of again twenty minutes on, to be
//! merged: main had moved once since in a path the head moved too,
//! a page of that crate's protocol. Weighing such a head again
//! builds its checks at the merge, minutes a writer waits behind
//! another writer's page. The merge's keeper let that yes stand by
//! a script of its own, which read the status, the two mains and
//! the paths; this is that rule, in the program every ask is handed
//! to.
//!
//! So an ask that finds a yes on its head at GitHub, naming the main
//! it was said at (`stamped.rs`), asks git what main has moved since
//! and which of those paths the head moves too. Where there is none,
//! or each is a page (`still/page.rs`) and git joins the head and
//! main clean, the yes stands: it is said and kept as an answer, and
//! nothing is built or weighed. The status is left as written, with
//! the main the head was weighed at. A path main holds as the head's
//! base did is no move. Anything else has the head weighed as it
//! would have been, and says which path it was, or what else.
//!
//! It is asked after the refusals that cost nothing and may have
//! come since the yes: a head main holds, one that crosses main, one
//! whose pull request is held and one that moves a file on the
//! person's side nobody read (`pull/mod.rs`). A critical finding a
//! round left since is asked after here (`earlier/critical.rs`).
//!
//! What it gives up, each said in `docs/net.md`:
//!
//! - GitHub's word is taken. Any login that may push can write the
//!   status (`stamped.rs`), so a yes written with no ask stands
//!   here, where a whole weighing trusts nothing GitHub holds.
//! - The checks that judge the whole tree aren't built, as they are
//!   at every merge a head is weighed for (`merged.rs`), but for the
//!   check of held counts where main has moved since the yes: a
//!   count the head raises over its figure, in room other merges
//!   took, lets the yes go (`merged/held/recount.rs`). Where that
//!   count can't be made the yes stands, and main's own run says
//!   after what was crossed.
//! - A page a program reads by a path this can't see lands joined
//!   and unread until main's own run (`still/page.rs`).
//! - A path of main's that is none of the head's is asked nothing
//!   unless it judges (`still/judge.rs`): a lock, the flake's own
//!   file, a file both changes lean on, a rule under `tests/rules/`.
//!   A yes that stands past a move of main within one ask stops for
//!   some of those (`weighed/apart.rs`).
//! - The yes's age is not asked: one a week old stands as one said
//!   a minute ago does.
//! - A pull request made a draft since the yes isn't marked ready
//!   again (`draft.rs`). GitHub merges no draft.

use std::path::Path;
use std::process::ExitCode;

use crate::ready::merged::held::recount::{Counted, counted, uncounted};
use crate::ready::stamped::Stood;
use crate::ready::{plainly, stands};
use crate::state::short;

mod judge;
mod page;

/// How many of the pages main moved a yes names.
const NAMED: usize = 3;

/// What a yes GitHub holds on a head stands past.
#[derive(Debug, PartialEq)]
struct Past {
    /// The main the yes was said at, by its whole name.
    at: String,
    /// The paths of the head's that main has moved since, each a
    /// page.
    pages: Vec<String>,
    /// Every path the head moves.
    files: Vec<String>,
}

/// The yes of the head at `commit`, by its whole name, said and kept
/// with nothing weighed, where `stood`, what GitHub was read to hold
/// on it, is a yes that names its main and origin's `main` has since
/// moved no path of the head's but pages git joins clean; a refusal
/// where a round has since left a critical finding for it. Nothing
/// where the head is to be weighed, which is said with why wherever
/// a yes named a main.
pub fn stands(commit: &str, main: &str, stood: &Stood) -> Option<ExitCode> {
    let Stood::Yes(Some(named)) = stood else {
        return None;
    };
    let tell = |line: &str| eprintln!("merge-net: {line}");
    let past = match past(Path::new("."), commit, main, named) {
        Ok(past) => past,
        Err(why) => {
            tell(&weighed(commit, named, main, &why));
            return None;
        }
    };
    if let Some(held) = crate::earlier::critical::held(commit) {
        tell(&held);
        return Some(ExitCode::FAILURE);
    }
    match recounted(&past, commit, main, &counted) {
        Ok(Some(counts)) => tell(&counts),
        Ok(None) => {}
        Err(why) => {
            tell(&weighed(commit, named, main, &why));
            return None;
        }
    }
    let said = said(commit, main, &past);
    Some(stands::yes(commit, &|| {
        println!("{said}");
        tell(&stands::left_to_merge(commit));
        crate::answers::keep(commit, crate::answers::Verdict::Ok, &past.files);
        super::beside(commit, main, &past.files);
        ExitCode::SUCCESS
    }))
}

/// What the held counts say of the yes on `commit` kept past `past`
/// at origin's `main`, made again by `count` where main has moved
/// since that yes and by nothing where it stands where it did: what
/// is said of them as the yes stands, a count that couldn't be made
/// among them, or `Err` with why the head is weighed instead.
fn recounted(
    past: &Past,
    commit: &str,
    main: &str,
    count: &dyn Fn(&str, &str) -> Counted,
) -> Result<Option<String>, String> {
    if past.at == main {
        return Ok(None);
    }
    match count(commit, main) {
        Counted::Stands(said) => Ok(Some(said)),
        Counted::Unmade(said) => Ok(Some(uncounted(&said))),
        Counted::Crossed(why) => Err(why),
    }
}

/// What the yes on the head at `commit`, said at the main `named`
/// names, stands past at origin's `main` in the repository at
/// `repo`; `Err` says why the head is weighed instead.
fn past(repo: &Path, commit: &str, main: &str, named: &str) -> Result<Past, String> {
    let git = |asked: &[&str]| crate::git_at(repo, asked);
    let whole = |rev: &str| git(&["rev-parse", "--verify", "--quiet", rev]);
    let at = whole(&format!("{named}^{{commit}}"))
        .map_err(|_| "git holds no one commit of that name here".to_owned())?;
    git(&["merge-base", "--is-ancestor", &at, main])
        .map_err(|_| "origin's main doesn't come after the main it was said at".to_owned())?;
    let base = git(&["merge-base", main, commit])?;
    let files = crate::touched_in(repo, &base, commit)?;
    let since = crate::touched_in(repo, &at, main)?;
    if let Some(judge) = judge::moved(repo, (&at, main), &since, &files) {
        return Err(judge);
    }
    let mut pages = Vec::new();
    for file in files.iter().filter(|file| since.contains(file)) {
        let stands = whole(&format!("{main}:{file}")).ok();
        if stands == whole(&format!("{base}:{file}")).ok() {
            // Main holds it as the head's base did: moved and put
            // back, or moved by what the head has taken in.
            continue;
        }
        let unfit = if stands.is_some() {
            page::unfit(file)
        } else {
            Some("main no longer holds it")
        };
        if let Some(why) = unfit {
            return Err(moved(file, why));
        }
        pages.push(file.clone());
    }
    let joined = crate::earlier::merged_tree(repo, main, commit)
        .ok_or("git doesn't join the head and main as it is clean")?;
    for file in &pages {
        if let Some(reader) = page::read_in(repo, &joined, file)? {
            let why = format!("{reader}, as code that reads it in would");
            return Err(moved(file, &why));
        }
    }
    Ok(Past { at, pages, files })
}

/// Why a head is weighed for `file`, which it and main have both
/// moved since its yes: `why` it is no page.
fn moved(file: &str, why: &str) -> String {
    format!(
        "main has since moved {}, which the head moves too and is no page a yes is kept \
         past: {why}",
        plainly(file)
    )
}

/// What is said where the yes GitHub holds on `commit`, said with
/// main at `named`, isn't kept at origin's `main`, for `why`.
fn weighed(commit: &str, named: &str, main: &str, why: &str) -> String {
    format!(
        "the yes GitHub holds on {}, said with main at {named}, isn't kept at origin's main \
         ({}) with nothing weighed, so the head is weighed: {}",
        short(commit),
        short(main),
        plainly(why)
    )
}

/// The yes of `commit` that stands at origin's `main` past `past`,
/// as it is said.
fn said(commit: &str, main: &str, past: &Past) -> String {
    let names: Vec<String> = past
        .pages
        .iter()
        .take(NAMED)
        .map(|page| plainly(page))
        .collect();
    let more = match past.pages.len().saturating_sub(NAMED) {
        0 => String::new(),
        more => format!(" and {more} more"),
    };
    let moved = match past.pages.len() {
        0 if past.at == main => "main stands where it did".to_owned(),
        0 => "main has since moved no path the head moves, and git joins the two clean".to_owned(),
        count => format!(
            "of the paths the head moves main has since moved only {}{more}, {} no code \
             names, which git joins clean and the run after the merge reads",
            names.join(", "),
            if count == 1 { "a page" } else { "each a page" }
        ),
    };
    format!(
        "ready: the yes GitHub holds on {}, said with main at {}, stands at origin's main \
         ({}) with nothing weighed again: {moved}",
        short(commit),
        short(&past.at),
        short(main)
    )
}

#[cfg(test)]
mod tests;
