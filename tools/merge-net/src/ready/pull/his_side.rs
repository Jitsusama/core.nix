//! A head that moves a file where a change can reach the person is
//! refused until a his-side reader has read it.
//!
//! Some files decide what the person is rung for, which rows of
//! theirs are laid, moved or dropped, whether their answer arrives
//! and what is posted in their name. `ready` weighs what a head
//! builds and nothing of that, so such a head merged with no one
//! having read what it does on the person's side. Those files are
//! listed in `tools/merge-net/his-side.txt`, a path or a folder a
//! line, read as origin's main has it and never the head's own copy,
//! so a head can't take a file it moves off the list.
//!
//! A head that moves a listed file from where it meets main wants a
//! commit status at GitHub named [`CONTEXT`], a yes, which a reader
//! writes with `merge-net his-side-read SHA ID` once the head is
//! read. The yes stands on the head itself, or on a commit under it
//! that main doesn't hold, where none of the listed files the head
//! moves differs between the two: taking main in leaves a read
//! standing unless main moved one of those files. The newest status
//! under the name speaks for a commit, however many statuses the
//! commit bears, and the newest commit that bears one speaks for the
//! head, so a reader's no on a later commit isn't passed over for a
//! yes under it. A reader writes a no with `--no`, and ready's log
//! keeps who wrote a yes it takes and the id it was written with.
//!
//! A read covers what the reader saw. Where origin's main has moved a
//! listed file the head moves too, since the commit read left main,
//! nobody has read what the two make together: a head behind that
//! main lands a join of both, and one that took main in and kept its
//! own side drops main's change. Such a read stands no more, and the
//! head is read as git joins it with main, its reader ending the id
//! with the main read (`his_side/joined.rs`): the head's own yes
//! then covers main as far as the main it names.
//!
//! Nothing is asked of a head that moves no listed file, nor of one
//! whose every commit over main undoes a merge main holds by exactly
//! what that merge changed: a revert waits on no reader. Only a
//! merge on main's own line of first parents is one, a landing: a
//! merge that took main into a branch which later landed is in main
//! too, and undoing it would drop main's changes unread. A landing
//! that was squashed is no merge, so its revert is read. No build
//! reads the list, so a head that moves it alone builds nothing of
//! merge-net; one that adds lines to it is asked nothing, and one
//! that strikes or changes a line is asked a read as for a listed
//! file, since the file the line named is asked of no more once it
//! lands. The list is held to the tree where a head moves it or a
//! file on it: a line the head adds, or whose file it takes away,
//! must name a path the head holds, unless a `~` marks it as still to
//! come. A mark left on a line whose file has come refuses nothing:
//! the line is asked of as any other, and the check says the mark
//! can be struck. A renamed file would else leave its line naming nothing and
//! its new place unguarded, with no word said.
//!
//! Statuses that can't be read are no yes: `ready` says what it
//! couldn't read and judges nothing of the head. What this gives up:
//! a head made again on a newer main is a new commit with none of
//! its own under it, so its yes is carried to it by hand where its
//! listed files are as they were read (`his_side/carry.rs`), and it
//! is read again where they aren't; no more than [`ASKED`]
//! commits are asked of GitHub, newest first, and a head with more
//! is told that none of those bears a read; and a checkout whose
//! origin isn't the repository merge-net watches reads no status, so
//! a head that moves a listed file gets no yes there.

use std::path::Path;
use std::process::ExitCode;

use super::super::stamped;
use crate::pulls;
use crate::state::short;

pub(super) mod added;
pub mod carry;
pub use carry::write as carried;

mod joined;

/// The list of the person's side, as origin's main has it.
const LIST: &str = "tools/merge-net/his-side.txt";

/// The name a read is written under.
pub const CONTEXT: &str = "his-side/read";

/// How long GitHub is given for each call, in seconds: an ask waits
/// this long on each commit it asks of where GitHub doesn't answer.
const WITHIN: u32 = 20;

/// How many commits GitHub is asked of at most, newest first.
const ASKED: usize = 10;

/// How many of the files a refusal names before it counts the rest.
const NAMED: usize = 5;

/// Who a his-side reader is and how one is asked, as a head that
/// wants one is told: a refusal that named a reader nobody could
/// look up left its writer asking who that is.
const READER: &str = "a his-side reader is a session outside the fence, named by the session \
                      that holds the say on what reaches the person, and is asked by a need \
                      put to the mesh about \"his-side read\" with the head's whole name; a \
                      reader inside the fence says its yes by question to one outside it, \
                      who writes it; a head whose every commit undoes a merge that landed \
                      on main is asked no read; a head made again from one that bears a \
                      yes has it carried by merge-net his-side-read NEW ID --carried OLD, \
                      where its listed files are as they were read";

/// What a commit's newest status under [`CONTEXT`] says: its state,
/// then who wrote it and the id it was written with, as ready's log
/// keeps them. Nothing where the commit bears none.
type Said = Option<(String, String)>;

/// What `ready` makes of a head and its readers.
#[derive(Debug, PartialEq, Eq)]
enum Read {
    /// Nothing is asked: the head moves no listed file, or undoes
    /// merges and nothing else.
    Unasked,
    /// A reader's yes stands on the commit `at`, for the listed
    /// `files` the head moves, written `by` whom and with which id.
    Stands {
        files: Vec<String>,
        at: String,
        by: String,
    },
    /// No yes stands for the listed `files` the head moves: no
    /// commit asked of bears a status, or the newest that bears one,
    /// `said` with its state, is no yes.
    Wanted {
        files: Vec<String>,
        said: Option<(String, String)>,
    },
    /// No yes stands for the listed `files` the head moves, and the
    /// head has more commits a yes could stand on than [`ASKED`], none
    /// of the newest of which bears a status: the rest went unasked.
    Unreached { files: Vec<String> },
    /// A reader's yes on the commit `at` covers origin's main no
    /// further than the read saw it, and main has since moved
    /// `since`, listed files the head moves too, so it covers
    /// nothing of what the two make together. `past` is how far the
    /// read saw main, the newest commit of main's that moved one of
    /// those files where git named it, and origin's main as it is.
    Outrun {
        files: Vec<String>,
        at: String,
        since: Vec<String>,
        past: (String, Option<String>, String),
    },
    /// The list the head would land names no path with `lines`, each
    /// one the head adds or takes the file of away.
    Unheld { lines: Vec<String> },
}

/// What `head` does to the person's side from where it meets origin's
/// main: the listed files it moves, and the lines of the list it
/// would land that name no path.
#[derive(Default)]
struct Side {
    files: Vec<String>,
    unheld: Vec<String>,
    spent: Vec<String>,
}

/// The path a `line` of the list names, and whether the line is
/// marked as naming a file still to come. A mark is a `?`, for a line
/// its owner hasn't read, or a `~`, each a word of its own after the
/// path: either is cut and the line counts all the same.
fn marked(line: &str) -> (&str, bool) {
    let (mut path, mut coming) = (line, false);
    while let Some(rest) = path
        .strip_suffix(['?', '~'])
        .filter(|rest| rest.ends_with(char::is_whitespace))
    {
        coming |= path.ends_with('~');
        path = rest.trim_end();
    }
    (path, coming)
}

/// The paths `text` lists, a line each, with whether each is marked
/// as still to come. Blank lines and those that open with `#` are
/// passed over.
fn listed(text: &str) -> Vec<(&str, bool)> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(marked)
        .collect()
}

/// Whether `file` is a test or a README, which a folder of the list
/// doesn't count: one named `README.md` or `tests.rs`, or one under a
/// folder named `tests`.
fn beside(file: &str) -> bool {
    let mut parts = file.rsplit('/');
    let name = parts.next().unwrap_or(file);
    name == "README.md" || name == "tests.rs" || parts.any(|part| part == "tests")
}

/// Whether `file` is on the `list`: named whole by a line, or under a
/// folder a line names and neither a test nor a README.
fn on(list: &[(&str, bool)], file: &str) -> bool {
    list.iter().any(|(line, _)| {
        if line.ends_with('/') {
            file.starts_with(*line) && !beside(file)
        } else {
            *line == file
        }
    })
}

/// Why a no is said where git or GitHub didn't say `what` of `head`.
fn unread(head: &str, what: &str, why: &str) -> String {
    format!(
        "merge-net couldn't read {what}, so it says no yes of {}: {why}; ask merge-net ready \
         again once that can be read from here",
        short(head)
    )
}

/// The list as origin's `main` has it in the repository at `repo`, or
/// nothing where main holds none: a main from before the list came.
fn read(repo: &Path, main: &str) -> Result<Option<String>, String> {
    let named = ["ls-tree", "--name-only", "--full-tree", main, "--", LIST];
    if crate::git_at(repo, &named)?.is_empty() {
        return Ok(None);
    }
    crate::said_at(repo, &["cat-file", "blob", &format!("{main}:{LIST}")]).map(Some)
}

/// The paths of `paths` that stand in the tree of `rev`, in the
/// repository at `repo`, a folder asked of by its name with no slash
/// after it, which is how each is given back.
fn standing(repo: &Path, rev: &str, paths: &[&str]) -> Result<Vec<String>, String> {
    if paths.is_empty() {
        return Ok(Vec::new());
    }
    let mut asked = vec!["ls-tree", "-z", "--name-only", "--full-tree", rev, "--"];
    asked.extend(paths.iter().map(|path| path.trim_end_matches('/')));
    let stand = crate::said_at(repo, &asked)?;
    let stand = stand.split('\0').filter(|path| !path.is_empty());
    Ok(stand.map(str::to_owned).collect())
}

/// What `head` does to the person's side from where it meets origin's
/// `main` in the repository at `repo` ([`Side`]). The files are those
/// main's list names, as git orders them, with the list itself where
/// the head strikes or changes a line it held when the head was cut.
/// The lines are read of the list that would land, the head's where
/// it moves the list and main's where it doesn't, and only where the
/// head moves the list or a file on it.
fn side(repo: &Path, head: &str, main: &str) -> Result<Side, String> {
    let Some(mains) = read(repo, main)? else {
        return Ok(Side::default());
    };
    let base = crate::git_at(repo, &["merge-base", main, head])?;
    let touched = crate::touched_in(repo, &base, head)?;
    let own = touched.iter().any(|file| file == LIST);
    let (lands, from) = if own {
        let lands = read(repo, head)?.unwrap_or_default();
        (lands, read(repo, &base)?.unwrap_or_default())
    } else {
        (mains.clone(), String::new())
    };
    let (list, lands, from) = (listed(&mains), listed(&lands), listed(&from));
    let named = |list: &[(&str, bool)], path: &str| list.iter().any(|(line, _)| *line == path);
    let struck = from.iter().any(|(line, _)| !named(&lands, line));
    let files: Vec<String> = touched
        .into_iter()
        .filter(|file| on(&list, file) || (struck && file == LIST))
        .collect();
    if files.is_empty() && !own {
        return Ok(Side::default());
    }
    let due: Vec<&str> = lands
        .iter()
        .filter(|(_, coming)| !coming)
        .map(|(line, _)| *line)
        .collect();
    let (now, then) = (standing(repo, head, &due)?, standing(repo, &base, &due)?);
    let stands = |at: &[String], line: &str| {
        let path = line.trim_end_matches('/');
        at.iter().any(|stood| stood == path)
    };
    let unheld = due
        .iter()
        .filter(|line| !stands(&now, line))
        .filter(|line| stands(&then, line) || (own && !named(&from, line)))
        .map(|line| (*line).to_owned())
        .collect();
    let coming: Vec<&str> = lands
        .iter()
        .filter(|(_, coming)| *coming)
        .map(|(line, _)| *line)
        .collect();
    let spent = standing(repo, head, &coming)?;
    Ok(Side {
        files,
        unheld,
        spent,
    })
}

/// What the list check says, and refuses nothing for, where `head`
/// holds what a line of the list it would land still marks as to
/// come: the mark can be struck. Such a line is asked of all the
/// same, so no file lands unread behind a mark left standing, and no
/// head that brings the file is turned back for the mark.
fn spent(repo: &Path, head: &str, main: &str) -> Option<String> {
    let Side { spent, .. } = side(repo, head, main).ok()?;
    if spent.is_empty() {
        return None;
    }
    Some(format!(
        "his-side: marked ~ as still to come in {LIST}, and held by this head: {}; the \
         mark can be struck",
        among(&spent)
    ))
}

/// The files of `files` origin's `main` has moved since `commit` left
/// it, in the repository at `repo`: what a read of `commit` saw none
/// of.
fn outrun(repo: &Path, commit: &str, main: &str, files: &[String]) -> Result<Vec<String>, String> {
    let left = crate::git_at(repo, &["merge-base", main, commit])?;
    moved_since(repo, &left, main, files)
}

/// The files of `files` origin's `main` has moved since its commit
/// `left`, in the repository at `repo`.
fn moved_since(
    repo: &Path,
    left: &str,
    main: &str,
    files: &[String],
) -> Result<Vec<String>, String> {
    let since = crate::touched_in(repo, left, main)?;
    Ok(since
        .into_iter()
        .filter(|file| files.contains(file))
        .collect())
}

/// What a yes on `commit`, whose status `said` who wrote it and with
/// which id, comes to for `head` and the listed `files` it moves,
/// against origin's `main` in the repository at `repo`: it stands,
/// or main has outrun it. Only the head's own yes covers a main it
/// names (`his_side/joined.rs`).
fn stood(
    repo: &Path,
    (head, commit, main): (&str, &str, &str),
    files: Vec<String>,
    said: String,
) -> Result<Read, String> {
    let seen = if commit == head {
        joined::seen(repo, head, main, &said)?
    } else {
        crate::git_at(repo, &["merge-base", main, commit])?
    };
    let since = moved_since(repo, &seen, main, &files)?;
    let at = commit.to_owned();
    if since.is_empty() {
        return Ok(Read::Stands {
            files,
            at,
            by: said,
        });
    }
    let last = joined::mover(repo, &seen, main, &since);
    let whole = format!("{main}^{{commit}}");
    let now = crate::git_at(repo, &["rev-parse", "--verify", &whole])?;
    Ok(Read::Outrun {
        files,
        at,
        since,
        past: (seen, last, now),
    })
}

/// Whether `commit` undoes a merge origin's `main` holds, by exactly
/// what that merge changed from its first parent. Git's own words in
/// the commit name the merge, and the two changes are held to each
/// other, so the words alone exempt nothing; a commit git can't say
/// this of undoes none.
fn undoes(repo: &Path, commit: &str, main: &str) -> bool {
    let Ok(said) = crate::git_at(repo, &["log", "-1", "--format=%P%n%B", commit]) else {
        return false;
    };
    let (parent, words) = said.split_once('\n').unwrap_or((said.as_str(), ""));
    let named = words
        .split("This reverts commit ")
        .nth(1)
        .and_then(|rest| rest.get(..40))
        .filter(|name| name.bytes().all(|byte| byte.is_ascii_hexdigit()));
    let Some(merge) = named else {
        return false;
    };
    if parent.is_empty() || parent.contains(' ') {
        return false;
    }
    let change = |from: &str, to: &str| {
        let raw = ["diff-tree", "-r", "--raw", "--no-renames"];
        crate::git_at(repo, &[raw, ["--no-abbrev", "-z", from, to]].concat())
    };
    let first = format!("{merge}^1");
    let second = format!("{merge}^2^{{commit}}");
    // Main's own line down to the merge: a merge main holds only
    // through a branch it landed is on no such line.
    let landed = format!("{first}..{main}");
    crate::git_at(repo, &["rev-list", "--first-parent", &landed])
        .is_ok_and(|line| line.lines().any(|landing| landing == merge))
        && crate::git_at(repo, &["rev-parse", "--verify", "--quiet", &second]).is_ok()
        && change(merge, &first).is_ok_and(|undone| change(parent, commit) == Ok(undone))
}

/// The commits `head` holds that origin's `main` doesn't, `head`
/// first and each before those under it.
fn over(repo: &Path, head: &str, main: &str) -> Result<Vec<String>, String> {
    let range = format!("{main}..{head}");
    let over = crate::git_at(repo, &["rev-list", "--topo-order", &range])?;
    Ok(over.lines().map(str::to_owned).collect())
}

/// What `ready` makes of `head` against origin's `main` in the
/// repository at `repo`, the state of a commit's newest status under
/// [`CONTEXT`] read by `state_of`: `Err` where git or GitHub didn't
/// say, which is no yes.
fn judged(
    repo: &Path,
    head: &str,
    main: &str,
    state_of: &dyn Fn(&str) -> Result<Said, String>,
) -> Result<Read, String> {
    let git = |why: String| unread(head, "which listed files it moves", &why);
    let Side { files, unheld, .. } = side(repo, head, main).map_err(git)?;
    if files.is_empty() && unheld.is_empty() {
        return Ok(Read::Unasked);
    }
    let over = over(repo, head, main).map_err(git)?;
    if !over.is_empty() && over.iter().all(|commit| undoes(repo, commit, main)) {
        return Ok(Read::Unasked);
    }
    if !unheld.is_empty() {
        return Ok(Read::Unheld { lines: unheld });
    }
    let mut asked = 0;
    for commit in &over {
        let same = commit == head
            || !crate::touched_in(repo, commit, head)
                .map_err(git)?
                .iter()
                .any(|file| files.contains(file));
        if !same {
            continue;
        }
        if asked == ASKED {
            return Ok(Read::Unreached { files });
        }
        asked += 1;
        let state = state_of(commit)
            .map_err(|why| unread(head, "whether a his-side reader has read it", &why))?;
        match state {
            Some((state, by)) if state == "success" => {
                return stood(repo, (head, commit, main), files, by).map_err(git);
            }
            Some((state, _)) => {
                let said = Some((commit.clone(), state));
                return Ok(Read::Wanted { files, said });
            }
            None => {}
        }
    }
    Ok(Read::Wanted { files, said: None })
}

/// How many of `what` there are, as a line says it.
fn count(many: usize, what: &str) -> String {
    if many == 1 {
        format!("1 {what}")
    } else {
        format!("{many} {what}s")
    }
}

/// The first of `named` as a refusal says them, with how many more
/// there are.
fn among(named: &[String]) -> String {
    let first: Vec<&str> = named.iter().take(NAMED).map(String::as_str).collect();
    let first = super::super::plainly(&first.join(", "));
    match named.len().saturating_sub(NAMED) {
        0 => first,
        more => format!("{first} and {more} more"),
    }
}

/// What ready's log says of `read`: that a read was asked, of how
/// many files, and the commit a yes stands on or what the head is
/// held for. Nothing where none was asked.
fn line(read: &Read) -> Option<String> {
    let files = |files: &[String]| count(files.len(), "file");
    match read {
        Read::Unasked => None,
        Read::Stands {
            files: moved,
            at,
            by,
        } => Some(format!(
            "his-side: asked, {}, read at {at} by {by}",
            files(moved)
        )),
        Read::Unreached { files: moved } => Some(format!(
            "his-side: asked, {}, held: no read on the {ASKED} newest commits asked",
            files(moved)
        )),
        Read::Wanted { files: moved, .. } => Some(format!(
            "his-side: asked, {}, held: no read stands",
            files(moved)
        )),
        Read::Outrun {
            files: moved, at, ..
        } => Some(format!(
            "his-side: asked, {}, held: origin's main moved one since the read at {at}",
            files(moved)
        )),
        Read::Unheld { lines } => Some(format!(
            "his-side: asked, held: {} of the list would name no path",
            count(lines.len(), "line")
        )),
    }
}

/// That a head moves `files` of the list, as it is told.
fn moves(files: &[String]) -> String {
    format!(
        "it moves {} of {LIST}, where a change can reach the person ({})",
        count(files.len(), "file"),
        among(files)
    )
}

/// What `needs` says of `head` where it moves a listed file from
/// where it meets `main` in the repository at `repo`: that `ready`
/// will want a reader's yes, so one is asked while the gate runs and
/// not after it. Nothing where none is asked. Where git didn't say,
/// that it didn't and why, so that a `needs` that says nothing of a
/// read means none is asked, and never that it couldn't tell.
pub fn owed(repo: &Path, head: &str, main: &str) -> Option<String> {
    let files = match moved_unread(repo, head, main) {
        Ok(files) if files.is_empty() => return None,
        Ok(files) => files,
        Err(why) => return Some(unsaid(head, main, &why)),
    };
    Some(format!(
        "his-side: merge-net ready will say no yes of {} until a his-side reader has read \
         it: {}; ask one to read {head} now; {READER}",
        short(head),
        moves(&files)
    ))
}

/// The listed files `head` moves from where it meets `main` in the
/// repository at `repo` that `ready` will want read: none where each
/// of its commits undoes a merge main holds. `Err` where git didn't
/// say.
fn moved_unread(repo: &Path, head: &str, main: &str) -> Result<Vec<String>, String> {
    let Side { files, .. } = side(repo, head, main)?;
    let over = over(repo, head, main)?;
    let undone = !over.is_empty() && over.iter().all(|commit| undoes(repo, commit, main));
    Ok(if undone { Vec::new() } else { files })
}

/// What `needs` says where git didn't say which listed files `head`
/// moves against `main`, for `why`: that it says nothing of a read,
/// and that `ready` reads it again.
fn unsaid(head: &str, main: &str, why: &str) -> String {
    format!(
        "his-side: merge-net needs couldn't read which files of {LIST} {} moves against \
         {main}, so it can't say whether merge-net ready will want a his-side reader's yes: \
         {why}; merge-net ready reads it again, and a head that moves a file of that list \
         can ask its reader now",
        short(head)
    )
}

/// What `head`, by its whole name, is refused with where `read` finds
/// no reader's yes that covers what lands: the listed files it
/// moves, what GitHub holds, and the command a reader writes the yes
/// with; or the lines of the list it would leave naming nothing.
fn refusal(head: &str, read: &Read) -> Option<String> {
    let at = short(head);
    let wanted = |files: &[String], lacks: &str| {
        format!(
            "merge-net says no yes of {at} until a his-side reader has read it: {}, and \
             {lacks}; ask a his-side reader to read {head}, who then writes the yes \
             with merge-net his-side-read {head} ID, ID being the id of the message \
             that says so; {READER}",
            moves(files)
        )
    };
    match read {
        Read::Unasked | Read::Stands { .. } => None,
        Read::Wanted { files, said } => {
            let lacks = match said {
                None => format!(
                    "GitHub holds no status named {CONTEXT} on it, nor on a commit under \
                     it that left those files as they are"
                ),
                Some((bears, state)) => format!(
                    "the newest status named {CONTEXT} that GitHub holds, on {}, says \
                     {state} and no yes",
                    short(bears)
                ),
            };
            Some(wanted(files, &lacks))
        }
        Read::Unreached { files } => {
            let lacks = format!(
                "none of the {ASKED} newest commits a yes could stand on bears a status \
                 named {CONTEXT} at GitHub, and merge-net asks no further under a head"
            );
            Some(wanted(files, &lacks))
        }
        Read::Outrun {
            files,
            at: under,
            since,
            past: (seen, last, main),
        } => {
            let last = last
                .as_ref()
                .map_or_else(String::new, |last| format!(", last in {last}"));
            Some(format!(
                "merge-net says no yes of {at} until a his-side reader has read what it and \
                 origin's main make together: {}, and the read on {} covers origin's main \
                 as far as {}, since when main moved {} too{last}, so it covers neither \
                 main's change nor the two joined; ask a his-side reader to read {head} \
                 as git joins it with origin's main {main} (git merge-tree --write-tree \
                 {main} {head}), who then writes the yes with merge-net his-side-read \
                 {head} \"ID, joined with {main}\", ID being the id of the message that \
                 says so; where git joins the two only with a clash, take origin's main \
                 in and push, and the head that stands is read; {READER}",
                moves(files),
                short(under),
                short(seen),
                among(since)
            ))
        }
        Read::Unheld { lines } => Some(format!(
            "merge-net says no yes of {at} while it would leave {LIST} naming what isn't \
             there: {} of it would name no path in the head ({}), each one this head adds \
             or takes the file of away; in this head, mend each to name where its file \
             is, strike it, or end it with a ~ of its own where its file is still to \
             come, then ask merge-net ready again",
            count(lines.len(), "line"),
            among(lines)
        )),
    }
}

/// What the newest status under [`CONTEXT`] says, read from `listed`:
/// a line for each such status of a commit, newest first, holding
/// its state, who wrote it and what it says, a tab between them.
/// Nothing where no status bears the name.
fn state(listed: &str) -> Said {
    let mut newest = listed.lines().next()?.split('\t');
    let mut said = |unsaid: &str| {
        let word = newest.next().filter(|word| !word.is_empty());
        word.unwrap_or(unsaid).to_owned()
    };
    let (state, by, id) = (said("no state"), said("nobody named"), said("no id"));
    Some((state, format!("{by}, {id}")))
}

/// [`state`] of the commit `sha`, read from a checkout whose origin
/// is `origin` by a merge-net that watches `watched`, GitHub asked by
/// `gh` for every status it holds on the commit, a page of a hundred
/// after another, and told to say those under [`CONTEXT`] alone: a
/// no under a hundred newer statuses of other names is still read.
fn state_by(
    origin: &Result<String, String>,
    watched: &str,
    sha: &str,
    gh: &dyn Fn(&[&str]) -> Result<String, String>,
) -> Result<Said, String> {
    let slug = origin.clone()?;
    if let Some(why) = stamped::elsewhere(&slug, watched) {
        return Err(why);
    }
    let statuses = format!("repos/{slug}/commits/{sha}/statuses?per_page=100");
    let named = format!(
        ".[] | select(.context == \"{CONTEXT}\") | [.state, .creator.login, .description] | @tsv"
    );
    let paged = ["api", "--paginate", statuses.as_str()];
    let told = ["--jq", named.as_str()];
    Ok(state(&gh(&[paged.as_slice(), told.as_slice()].concat())?))
}

/// What `commit`, by its whole name, is refused with where it moves
/// a listed file from where it meets origin's `main` and no reader's
/// yes stands, in the repository at `repo`; nothing where none is
/// asked or one stands, which ready's log is told. `Err` where git or
/// GitHub didn't say, which is no yes and judges nothing of the head.
pub fn told(repo: &Path, commit: &str, main: &str) -> Result<Option<String>, String> {
    let watched =
        std::env::var("MERGE_NET_REPOSITORY").unwrap_or_else(|_| crate::REPOSITORY.to_owned());
    let origin = pulls::origin();
    let read = judged(repo, commit, main, &|sha| {
        state_by(&origin, &watched, sha, &|asked| {
            pulls::gh_within(WITHIN, asked)
        })
    })?;
    if let Some(line) = line(&read) {
        eprintln!("merge-net: {line}");
    }
    if let Some(spent) = spent(repo, commit, main) {
        eprintln!("merge-net: {spent}");
    }
    Ok(refusal(commit, &read))
}

/// What `gh` is asked, to write a reader's `yes`, or its no, on the
/// commit `sha` of the repository `slug`, with `id` as what it says.
fn marking(slug: &str, sha: &str, id: &str, yes: bool) -> Vec<String> {
    let state = if yes { "success" } else { "failure" };
    [
        "api",
        "--method",
        "POST",
        &format!("repos/{slug}/statuses/{sha}"),
        "-f",
        &format!("state={state}"),
        "-f",
        &format!("context={CONTEXT}"),
        "-f",
        &format!("description={id}"),
    ]
    .map(str::to_owned)
    .to_vec()
}

/// [`write`], from a checkout whose origin is `origin` by a merge-net
/// that watches `watched`, GitHub asked by `gh`. What failed says
/// its own way on: a checkout of another repository is left for one
/// of the watched, and a GitHub that didn't answer or wouldn't take
/// the status is asked again, which another checkout mends nothing of.
fn written_by(
    origin: Result<String, String>,
    watched: &str,
    (sha, id, yes): (&str, &str, bool),
    gh: &dyn Fn(&[&str]) -> Result<String, String>,
) -> Result<(), String> {
    let unwritten = |why: String, way: &str| {
        format!(
            "merge-net wrote nothing on {}, so what ready asks of it stands as it was: \
             {why}; ask merge-net his-side-read again {way}",
            short(sha)
        )
    };
    let elsewhere = "from a checkout of the repository merge-net watches";
    let slug = origin.map_err(|why| unwritten(why, elsewhere))?;
    if let Some(why) = stamped::elsewhere(&slug, watched) {
        return Err(unwritten(why, elsewhere));
    }
    let asked = marking(&slug, sha, id, yes);
    let asked: Vec<&str> = asked.iter().map(String::as_str).collect();
    let unanswered = "once GitHub answers, from a session whose gh may write a status there";
    gh(&asked)
        .map(drop)
        .map_err(|why| unwritten(why, unanswered))
}

/// Write a reader's yes on the commit `sha`, by its whole name, at
/// GitHub under [`CONTEXT`], with `id`, the id of the message that
/// says the commit was read, as what the status says; or, with `no`,
/// the reader's no, which takes back a yes written on the commit and
/// speaks for every commit under it.
pub fn write(sha: &str, id: &str, no: bool) -> Result<ExitCode, String> {
    let watched =
        std::env::var("MERGE_NET_REPOSITORY").unwrap_or_else(|_| crate::REPOSITORY.to_owned());
    written_by(pulls::origin(), &watched, (sha, id, !no), &|asked| {
        pulls::gh_within(WITHIN, asked)
    })?;
    let read = if no { "read and refused" } else { "read" };
    println!("his-side: {sha} is written as {read}, by {id}");
    Ok(ExitCode::SUCCESS)
}

#[cfg(test)]
mod tests;
