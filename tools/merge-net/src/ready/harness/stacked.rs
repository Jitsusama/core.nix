//! A pass made early, over an older main, stands once main holds what
//! lay under the head.
//!
//! A head cut on another that is not yet main is gated against the
//! main of then. Once the head under it lands, main's `harness/` is no
//! longer that base's, though every move of it is one the head holds
//! and its gate ran: the head left main at the landed head, and main's
//! folder is that commit's still, which is asked before any pass is
//! read. What such a pass never met is main's own copies of what the
//! gate judges by: its scripts, its counting rules and their lists.
//! Main names them, a path a line as git reads a glob from the top of
//! the tree, in `judged-by-main.txt` among the harness's scripts; a
//! line opening `#` is a comment and a blank one is passed over.
//!
//! Not every judge that moves leaves such a pass short. Main's folder
//! is one the head holds, so the newer copy of a judge the landed head
//! moved is the head's own, and the head's own lanes ran by it in the
//! head's checkout: Biome by its config over the head's files, the
//! type check by its settings, and the rules the folder keeps under
//! `harness/tests/package` with their lists. No merged run is read
//! for such a head, since none is owed where main holds the folder as
//! the head left it, and no run after the pass runs a lane. So a file
//! that decides what a lane runs, which tests a change reaches or
//! whether the hosts' tests are owed, is a judge the pass never met
//! and nothing meets after. Main names those among its judges in a
//! second list written as the first is, `lanes-decided-by-main.txt`
//! beside it, and the harness's own gate voids a pass by that list
//! alone. So a pass is held to it here too, wherever main keeps it
//! ([`held_to`]): a pass that gate lets stand was else refused here
//! for a judge it never owed.
//!
//! What that gives up: a judge the gate runs from main's copy alone,
//! moved by the head under this one, never ran against this head as
//! main now holds it. Those are the gate's own scripts off the list of
//! lanes, and the count rules `harness/scripts/merge-gate.sh` lays
//! from main, which judged this head by the older main's copy of each
//! rule and held its lists to the older main's. The net after the
//! merge is the first to see what that lets by.
//!
//! A main that
//! keeps no list of lanes, one from before there was one or one that
//! took it back out, holds a pass to the longer list as it did. A
//! list of lanes that names no path, or holds a line that names no
//! file, is said as that list's own fault, and the longer one isn't
//! asked in its place.
//!
//! The pass stands where the base is a commit the head left main at
//! or before, its log says its run held nothing against the base, and
//! main has moved none of those paths nor the list since. The log's
//! line is asked for since a gate excuses a failure the base's own
//! checkout shares, and an older main may share one that the head
//! under this one mended.
//!
//! A gate names as its base origin's main as it runs, which is past
//! where the head left main whenever main moved meanwhile; one main
//! moved under names the main its whole gate began on. A pass whose
//! base is past the fork is read as one over that fork where main
//! moved nothing under
//! the harness's folder, nor the list nor a path it names, from the
//! fork to the base: the gate then met what it would have met there.
//! Only a commit of main's own line past the fork is such a base: a
//! pull's own commit, which main holds too, was never main.
//!
//! The list is read from origin's main, never from the head. A main
//! with no list lets no such pass stand and says nothing of one, and
//! one whose list names no path lets none stand either, nor one with
//! a line that names no file main holds: a judge mistyped or since
//! renamed would else go unread.
//!
//! A merged run (`merged.rs`) is made with an older main too, and is
//! held to the longer list since that main ([`judged_alike`]); the
//! pass read beside it is then held to no more than a base main
//! holds. The list of lanes isn't asked there. Such a head stands
//! beside a move of main's that it doesn't hold, so its own lanes ran
//! by no copy main now has, and the run is what judges it by main's
//! newer copies: a judge main moved after the run's own main never
//! met the head, so the run is laid again, which runs no lane. A yes
//! kept past a move of main leans on the same run, and is let go by
//! the longer list too ([`moved_a_judge`]).

use std::path::Path;

use super::{Based, JUDGED, merged};
use crate::state::short;

/// The list of what the harness's gate judges by main's own copy, as
/// the tree keeps it: a merged run and a yes past a move of main are
/// held to it, and so is a pass where main keeps no list of lanes.
const LIST: &str = "harness/scripts/judged-by-main.txt";

/// The list of those judges that decide what a lane runs, as the tree
/// keeps it: a pass is held to it wherever main keeps it.
const LANES: &str = "harness/scripts/lanes-decided-by-main.txt";

/// The list origin's `main` holds a pass to in the repository at
/// `repo`, as the tree keeps it: its list of lanes, and the longer
/// list where it keeps none.
fn held_to(repo: &Path, main: &str) -> Result<&'static str, String> {
    let lanes = merged::kept_at(repo, main, LANES)?;
    Ok(lanes.map_or(LIST, |_| LANES))
}

/// What the harness's gate does by the paths `list` names, as a head
/// is told of them.
fn does_by(list: &str) -> &'static str {
    if list == LANES {
        "decides a lane's run"
    } else {
        "judges"
    }
}

/// The line a gate writes in its log where its run held nothing
/// against the base it judged the head beside, whole: its run never
/// checked the base out, so excused nothing by it.
pub(super) const UNHELD: &str = "held against the base: nothing";

/// The paths `text`, main's list, names.
pub(super) fn listed(text: &str) -> Vec<&str> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect()
}

/// How a line of the list is asked of git: a glob from the tree's top.
fn as_glob(path: &str) -> String {
    format!(":(top,glob){path}")
}

/// The files under `named` that differ between `from` and `to` in the
/// repository at `repo`, in order.
fn differing(
    repo: &Path,
    (from, to): (&str, &str),
    named: impl Iterator<Item = String>,
) -> Result<Vec<String>, String> {
    let asked: Vec<String> = ["diff", "--name-only", "--no-renames", "-z", from, to, "--"]
        .into_iter()
        .map(str::to_owned)
        .chain(named)
        .collect();
    let asked: Vec<&str> = asked.iter().map(String::as_str).collect();
    let mut moved: Vec<String> = crate::gits::names(repo, &asked)?.into_iter().collect();
    moved.sort_unstable();
    Ok(moved)
}

/// Whether `line`, one of main's list, lies under the harness's
/// folder. One that steps up a folder is read as outside it: it
/// opens on the folder's name and may name any file of the tree.
fn in_folder(line: &str) -> bool {
    super::top(line) == super::JUDGED && line.split('/').all(|part| part != "..")
}

/// A line of `paths`, main's list, that names no file origin's
/// `main` holds in the repository at `repo`: the first that lies
/// outside the harness's folder, which may mean any file, or the
/// first of all where each lies under it. A line under the folder
/// set above one outside it would else hide that one.
fn unnamed<'a>(repo: &Path, main: &str, paths: &[&'a str]) -> Result<Option<&'a str>, String> {
    let mut first = None;
    for path in paths {
        let empty = crate::gits::NO_FILE;
        let held = differing(repo, (empty, main), [as_glob(path)].into_iter())?;
        if held.is_empty() && !in_folder(path) {
            return Ok(Some(path));
        }
        if held.is_empty() {
            first = first.or(Some(*path));
        }
    }
    Ok(first)
}

/// What stands in the way of reading main's list, `what` it was.
fn unread(what: &'static str) -> impl Fn(String) -> Option<String> {
    move |why| {
        Some(format!(
            "git didn't say {what}: {}",
            super::super::plainly(&why)
        ))
    }
}

/// The lines of `list` as origin's `main` keeps it in the repository
/// at `repo`: nothing where main keeps none, and why not where its
/// list names no path.
fn list_of(repo: &Path, main: &str, list: &str) -> Result<String, Option<String>> {
    let held = merged::kept_at(repo, main, list).map_err(unread(
        "whether origin's main keeps a list of what its gate judges by",
    ))?;
    let Some(id) = held else {
        return Err(None);
    };
    let text = crate::said_at(repo, &["cat-file", "blob", &id])
        .map_err(unread("what origin's main's list holds"))?;
    if listed(&text).is_empty() {
        return Err(Some(format!("origin's main's {list} names no path")));
    }
    Ok(text)
}

/// Why a pass over `base` wasn't judged as origin's `main` would
/// judge, by the `paths` main's `list` names in the repository at
/// `repo`: main has moved one of them or the list since, or a line
/// names no file main holds.
fn judges_moved(
    repo: &Path,
    base: &str,
    main: &str,
    (list, paths): (&str, &[&str]),
) -> Result<(), Option<String>> {
    let named = [format!(":(top){list}")]
        .into_iter()
        .chain(paths.iter().map(|path| as_glob(path)));
    let moved = differing(repo, (base, main), named)
        .map_err(unread("what origin's main moved of its list"))?;
    if let Some(such) = moved.first() {
        return Err(Some(format!(
            "origin's main has moved {} path(s) its gate {} by main's own copy ({list}) \
             since {}, such as {}",
            moved.len(),
            does_by(list),
            short(base),
            super::super::plainly(such)
        )));
    }
    let unnamed =
        unnamed(repo, main, paths).map_err(unread("which files origin's main's list names"))?;
    match unnamed {
        None => Ok(()),
        Some(line) => Err(Some(format!(
            "origin's main's {list} holds the line {}, which names no file origin's main \
             holds, so a judge may go unread",
            super::super::plainly(line)
        ))),
    }
}

/// Whether a merged run made with `base`, an older main, was judged
/// as origin's `main` judges in the repository at `repo`: why not
/// where main keeps no list, or has moved what it names since. The
/// list is the longer one, whatever list of lanes main keeps: the
/// run is what judges a head again by a judge main moved, so one
/// made before the move never did.
pub(super) fn judged_alike(repo: &Path, base: &str, main: &str) -> Result<(), String> {
    let unlisted = || {
        format!(
            "origin's main keeps no {LIST}, so whether it has moved what its gate judges \
             by since {} wasn't read",
            short(base)
        )
    };
    let judged = list_of(repo, main, LIST)
        .and_then(|text| judges_moved(repo, base, main, (LIST, &listed(&text))));
    judged.map_err(|why| why.unwrap_or_else(unlisted))
}

/// Why main's list can't say whether main moved what its gate
/// judges by.
#[derive(Debug, PartialEq, Eq)]
pub enum Unlisted {
    /// Main keeps no list.
    Unkept,
    /// Its list names no path.
    Pathless,
    /// This line of its list names no file main holds.
    Stale(String),
}

impl Unlisted {
    /// The word a line of `through.jsonl` keeps for it: each is
    /// another mend of main's list, so each is counted apart.
    pub(super) fn word(&self) -> &'static str {
        match self {
            Self::Unkept => "met-unkept",
            Self::Pathless => "met-pathless",
            Self::Stale(_) => "met-stale",
        }
    }

    /// Whether its stale line lies outside the harness's folder, and
    /// so may mean any file.
    pub(super) fn astray(&self) -> bool {
        matches!(self, Self::Stale(line) if !in_folder(line))
    }

    /// Whether it may hide a judge among `moved`, the files main
    /// moved: one of them lies under the harness's folder, as each
    /// line of the list does, or its stale line lies outside it. A
    /// main that moved a page alone moved no judge such a list could
    /// name, and one stale line had every head of the harness's
    /// weighed again at every move of main, the head that mends the
    /// list among them.
    pub(super) fn may_hide(&self, moved: &[String]) -> bool {
        self.astray() || super::asked_of(moved).is_some()
    }

    /// How a head is told of it.
    pub(super) fn said(&self) -> String {
        let untold = "so what its gate judges by, and whether main moved it, can't be told";
        match self {
            Self::Unkept => format!("main keeps no {LIST}, {untold}"),
            Self::Pathless => format!("main's {LIST} names no path, {untold}"),
            Self::Stale(line) => format!(
                "main's {LIST} holds the line {}, which names no file main holds, so a \
                 file its gate judges by may have moved unread",
                super::super::plainly(line)
            ),
        }
    }
}

/// The first path origin's main moved, from `at` to `is` in the
/// repository at `repo`, that the list `is` keeps names, or why that
/// list can't say: main keeps none, it names no path, or a line of
/// it names no file main holds. A stacked pass is refused for each
/// ([`judges_moved`]), and a head that stands by its paths is met
/// by each where it may hide a judge among what main moved
/// ([`Unlisted::may_hide`]), since a list that reads nothing would
/// else pass every judge by unread. The list's own move is asked
/// beside this by its name (`met.rs`). The list is the longer one
/// whatever list of lanes main keeps, as a merged run's is
/// ([`judged_alike`]): a head that stands past a move may stand by
/// such a run.
pub(super) fn moved_a_judge(
    repo: &Path,
    at: &str,
    is: &str,
) -> Result<Result<Option<String>, Unlisted>, String> {
    let Some(list) = merged::kept_at(repo, is, LIST)? else {
        return Ok(Err(Unlisted::Unkept));
    };
    let text = crate::said_at(repo, &["cat-file", "blob", &list])?;
    let paths = listed(&text);
    // Asked of no path, git would name every file main moved.
    if paths.is_empty() {
        return Ok(Err(Unlisted::Pathless));
    }
    let globs = paths.iter().map(|path| as_glob(path));
    if let Some(file) = differing(repo, (at, is), globs)?.into_iter().next() {
        return Ok(Ok(Some(file)));
    }
    let stale = unnamed(repo, is, &paths)?;
    Ok(stale.map_or(Ok(None), |line| Err(Unlisted::Stale(line.to_owned()))))
}

/// How a pass over `based`, a base whose `harness` main no longer has,
/// stands all the same for `commit` on `main` in the repository at
/// `repo`: nothing where main keeps no list to hold it to
/// ([`held_to`]), so offers no such reading, and why not where it
/// keeps one.
pub(super) fn stands(
    repo: &Path,
    based: &Based,
    main: &str,
    commit: &str,
) -> Result<String, Option<String>> {
    let list = held_to(repo, main).map_err(unread(
        "whether origin's main keeps a list of what decides a lane's run",
    ))?;
    let text = list_of(repo, main, list)?;
    let paths = listed(&text);
    let named = (list, paths.as_slice());
    let base = based.name;
    let left = crate::git_at(repo, &["merge-base", main, commit])
        .map_err(unread("where the head left origin's main"))?;
    let under = within(repo, base, &left).map_err(unread(
        "whether the head left origin's main past the pass's base",
    ))?;
    let fork = if under {
        None
    } else {
        Some(forked(repo, base, (main, commit, &left), named)?)
    };
    if !based.unheld {
        return Err(Some(format!(
            "its log holds no line «{UNHELD}», so its run may have excused a failure {} \
             shares and origin's main has mended",
            short(base)
        )));
    }
    judges_moved(repo, fork.as_deref().unwrap_or(base), main, named).map_err(|why| {
        // The log names the base alone, so the fork is said for what it is.
        match (&fork, why) {
            (Some(fork), Some(why)) => Some(format!(
                "{why}; {} is where the head left origin's main, and the pass over {}, a \
                 main past it, is read as one over it",
                short(fork),
                short(base)
            )),
            (_, why) => why,
        }
    })?;
    let rest = format!(
        "every move of {JUDGED}/ since being one the head holds; its run held nothing \
         against that base"
    );
    let does = does_by(list);
    Ok(match fork {
        None => format!(
            "over {}, an older main, since which origin's main has moved nothing its \
             gate {does} by main's own copy ({list}), {rest}",
            short(base)
        ),
        Some(fork) => format!(
            "over {}, a main past {}, where the head left it: between the two origin's \
             main moved nothing under {JUDGED}/ nor that its gate {does} by main's own \
             copy ({list}), and since {} nothing of that list, {rest}",
            short(base),
            short(&fork),
            short(&fork)
        ),
    })
}

/// Whether `old` is `new` or a commit under it in the repository at
/// `repo`, by git's own word.
fn within(repo: &Path, old: &str, new: &str) -> Result<bool, String> {
    super::super::which::past::under(repo, old, new)
}

/// Whether `base` is a commit origin's `main` was at past `fork` in
/// the repository at `repo`: one of main's own line, by first parents.
pub(super) fn on_line(repo: &Path, base: &str, (fork, main): (&str, &str)) -> Result<bool, String> {
    let whole = crate::git_at(
        repo,
        &["rev-parse", "--verify", &format!("{base}^{{commit}}")],
    )?;
    let line = crate::said_at(
        repo,
        &["rev-list", "--first-parent", &format!("{fork}..{main}")],
    )?;
    Ok(line.lines().any(|at| at == whole))
}

/// Where `commit` left origin's `main` before `base`, a main past that
/// fork and so not under `left`, where the head left main as it is
/// now, in the repository at `repo`: the commit a pass over `base` is
/// read as one over. Why not where `base` is no main, or main moved
/// the harness's folder, its `list` or one of the `paths` that names
/// from the fork to `base`.
fn forked(
    repo: &Path,
    base: &str,
    (main, commit, left): (&str, &str, &str),
    (list, paths): (&str, &[&str]),
) -> Result<String, Option<String>> {
    let not_left = format!(
        "{} is no commit the head left origin's main at or before",
        short(base)
    );
    let fork = crate::git_at(repo, &["merge-base", base, commit])
        .map_err(unread("where the head parts from the pass's base"))?;
    let a_main = within(repo, &fork, left)
        .and_then(|under| Ok(under && on_line(repo, base, (&fork, main))?))
        .map_err(unread(
            "whether the pass's base is a main past where the head left it",
        ))?;
    if !a_main {
        return Err(Some(not_left));
    }
    let named = [format!(":(top){JUDGED}"), format!(":(top){list}")]
        .into_iter()
        .chain(paths.iter().map(|path| as_glob(path)));
    let moved = differing(repo, (&fork, base), named)
        .map_err(unread("what origin's main moved before the pass's base"))?;
    match moved.first() {
        None => Ok(fork),
        Some(such) => Err(Some(format!(
            "{not_left}, and from {}, where it did, to there origin's main moved {} \
             path(s) under {JUDGED}/ or of what its gate {} by ({list}), such as {}",
            short(&fork),
            moved.len(),
            does_by(list),
            super::super::plainly(such)
        ))),
    }
}

#[cfg(test)]
#[path = "stacked_tests.rs"]
mod tests;
