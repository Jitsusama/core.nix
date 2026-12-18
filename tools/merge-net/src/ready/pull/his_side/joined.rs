//! A reader's yes that names the main it read the head joined with.
//!
//! A yes that names no main saw its commit alone, so it stands no
//! more once origin's main moves a listed file the commit moves too.
//! On 18 December one merge that moved two listed files so ended
//! six standing yeses at once, of heads git joins with main with no
//! clash, and each owed a new head and its whole road again only so
//! that a status could sit on a commit that holds main's move. A
//! reader who read what git makes of the head and a main says so by
//! ending the id with [`NAMES`] and that main's forty hex, and the
//! yes then covers origin's main as far as that commit: it stands
//! until main moves, after it, a listed file the head moves.
//!
//! Only the head's own yes covers a main it names. A head that took
//! main in and kept its own side of a listed file lands that side,
//! which is not what git makes of the commit under it and main, so a
//! yes found under the head is held to where its commit left main.
//! The main named is one origin's main holds, no older than where
//! the head itself left main; and git joins the head with origin's
//! main as it is with no clash, since a head that clashes is made
//! again and read then. A yes that names anything else is held as
//! one that names no main.

use std::path::Path;

use crate::ready::which::merge_of;
use crate::state::short;

/// What opens the main a yes names, after its id.
const NAMES: &str = ", joined with ";

/// The main a yes names as the one its reader read the head joined
/// with, from what the status `said`: forty hex in small letters,
/// last, after [`NAMES`]. Nothing where it ends in no such name.
pub(super) fn named(said: &str) -> Option<&str> {
    let (_, main) = said.rsplit_once(NAMES)?;
    let hex = |byte: u8| matches!(byte, b'0'..=b'9' | b'a'..=b'f');
    (main.len() == 40 && main.bytes().all(hex)).then_some(main)
}

/// How far along origin's `main` the head's own yes covers, in the
/// repository at `repo`, by what its status `said`: the main it
/// names, where that is one the yes may name (the module's words);
/// else where `head` left main.
pub(super) fn seen(repo: &Path, head: &str, main: &str, said: &str) -> Result<String, String> {
    let own = crate::git_at(repo, &["merge-base", main, head])?;
    let Some(named) = named(said) else {
        return Ok(own);
    };
    // Git leaves with 1 where one isn't under the other and with more
    // for a name that is no commit here: either way the main named
    // isn't one the yes may name, and the head is held as it was.
    let under = |below: &str, above: &str| {
        crate::git_at(repo, &["merge-base", "--is-ancestor", below, above]).is_ok()
    };
    let joins = || matches!(merge_of(repo, main, head), Ok(Some(_)));
    if under(named, main) && under(&own, named) && joins() {
        Ok(named.to_owned())
    } else {
        Ok(own)
    }
}

/// The newest commit on origin's `main`'s own line since `left`
/// that moved one of `files`, by its short name, in the repository
/// at `repo`. Nothing where git names none: the refusal names the
/// files all the same.
pub(super) fn mover(repo: &Path, left: &str, main: &str, files: &[String]) -> Option<String> {
    let range = format!("{left}..{main}");
    let mut asked = vec!["rev-list", "--first-parent", "-1", range.as_str(), "--"];
    asked.extend(files.iter().map(String::as_str));
    let newest = crate::git_at(repo, &asked).ok()?;
    (!newest.is_empty()).then(|| short(&newest).to_owned())
}
