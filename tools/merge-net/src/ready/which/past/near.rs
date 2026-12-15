//! The second term: whether a line main changed since a run lies
//! near one the head changed, in a file both moved.
//!
//! Code is held by its nearness: ten lines or fewer between two
//! changes, in the merged file, fail the run. Two kinds of file are
//! set aside. The old-words list, whose lines each stand alone and
//! which the first term holds by its own lines (`list.rs`). And each
//! page under the folder, a file of Markdown: nothing compiles a
//! page, so the library's run can't have turned on one, and two
//! heads that each reword a line of one paragraph would run it again
//! for nothing. What a change beside another can break in a page is
//! what reads the page, and that its writer runs again on the
//! merge's tree where a case reads it, and is nothing where none
//! does.

use std::path::Path;

use super::super::{Meeting, files, list, listed, page as pinned};
use super::{counted, lines};
use crate::ready::plainly;

/// How many lines from one of the head's a line of main's is near.
const NEAR: usize = 10;

/// What is said of the old-words list, set aside.
const LIST_ASIDE: &str = " the old-words list aside, which the first term holds,";

/// The page of the calls, which the sources' program holds to the
/// crate's code.
const CALLS: &str = "mycelium/tests/calls.md";

/// What reads the folder's pages, which a head's writer runs again
/// where a page a case reads is set aside: ready runs none of it.
const READERS: &str = "`cargo test --test written --test mission_written --test idle_written \
     --test sources`, `bash scripts/protocol-pages-test.sh scripts/protocol-pages.sh .` from \
     mycelium/ in the crate's shell and rumdl";

/// Whether git's name for a file is a page's: a file of Markdown.
pub(super) fn page(file: &str) -> bool {
    Path::new(file.trim_end_matches('"'))
        .extension()
        .is_some_and(|kind| kind == "md")
}

/// Whether a case of the crate's reads the page `file`: one of the
/// pages the road names, or the page of the calls.
fn read(file: &str) -> bool {
    pinned(file) || file == CALLS
}

/// The lines from `first` to `last`, as they are said.
fn span((first, last): (usize, usize)) -> String {
    if first == last {
        format!("line {first}")
    } else {
        format!("lines {first} to {last}")
    }
}

/// How many lines lie from one span to the other: none where they
/// share a line.
pub(super) fn apart(one: (usize, usize), other: (usize, usize)) -> usize {
    if one.1 < other.0 {
        other.0 - one.1
    } else {
        one.0.saturating_sub(other.1)
    }
}

/// What fails the term in `code`: of each file where a line main
/// changed since the tree `ran` lies near one the head changed, in
/// the merge's `tree`, the nearest two.
fn near(met: &Meeting, tree: &str, ran: &str, code: &[&str]) -> Result<Vec<String>, String> {
    let mut failed = Vec::new();
    for &file in code {
        let changes = |from: &str| lines::between(&met.repo, from, tree, Some(file));
        let (heads, mains) = (changes(&met.main)?, changes(ran)?);
        let nearest = heads
            .iter()
            .flat_map(|head| {
                mains
                    .iter()
                    .map(move |main| (apart(head.covers(), main.covers()), head, main))
            })
            .filter(|(lies, ..)| *lies <= NEAR)
            .min_by_key(|(lies, ..)| *lies);
        if let Some((lies, head, main)) = nearest {
            failed.push(format!(
                "in {} main's {} and the head's {} lie {} apart",
                plainly(file),
                span(main.covers()),
                span(head.covers()),
                counted(lies, "line")
            ));
        }
    }
    Ok(failed)
}

/// What is said of `pages` set aside: how many, how many of them a
/// case reads, and what is run again for those. Nothing where none
/// is.
fn aside(pages: &[&str]) -> String {
    if pages.is_empty() {
        return String::new();
    }
    let all = counted(pages.len(), "page");
    match pages.iter().filter(|file| read(file)).count() {
        0 => format!(" {all} aside, which no nearness fails and no case reads, asking no run,"),
        read => format!(
            " {all} aside, which no nearness fails, {read} of them read by a case, so its \
             writer runs {READERS} again on the merge's tree, and nothing else for them,"
        ),
    }
}

/// The second term as it is told, and whether it passed, of `both`
/// over the merge's `tree` since the tree `ran`. The list and the
/// folder's pages are set aside and said so: no nearness there fails
/// a run.
pub(super) fn second(
    met: &Meeting,
    tree: &str,
    ran: &str,
    both: &[&str],
) -> Result<(bool, String), String> {
    let (pages, rest): (Vec<&str>, Vec<&str>) = both.iter().partition(|file| page(file));
    let (lists, code): (Vec<&str>, Vec<&str>) = rest.iter().partition(|file| list::is(file));
    let failed = near(met, tree, ran, &code)?;
    if !failed.is_empty() {
        let failed = listed(failed.into_iter());
        return Ok((false, format!("(2) FAILED: {failed}")));
    }
    let list = if lists.is_empty() { "" } else { LIST_ASIDE };
    Ok((
        true,
        format!(
            "(2) passed: in the {} both moved since,{list}{} no line main changed lies {NEAR} \
             lines or fewer from one the head changed, in the merged file",
            files(code.len()),
            aside(&pages)
        ),
    ))
}
