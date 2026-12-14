//! Whether a run made on a merge's tree still stands once main has
//! moved past the main it was made with: told, term by term, and
//! refused only where the merge's tree doesn't compile.
//!
//! The road (`mod.rs`) asks a run on the merge's tree made since main
//! last moved one of the head's files. Where main moves a head's
//! files often, each green run is stale as it ends and the head never
//! lands; a run main moved past still proves the head where four
//! terms hold, and a writer who counted them by hand would count them
//! wrong.
//!
//! The writer names the main its run was made with in [`RAN_WITH`],
//! by its whole id, and what main moved since is read from there; with none named it
//! is read since the head's base, which asks more. Where main moved
//! none of the head's files since, a named run stands as it is.
//!
//! The terms. (1) Git merges the head with main with no conflict and
//! each file both moved since their base reads the same over that
//! merge as at the head, as the road reads it. (2) In each file both
//! moved since the run, no line main changed lies ten lines or fewer
//! from one the head changed, in the merged file: the old-words list
//! aside, whose lines each stand alone and which the first term
//! holds, by its own lines where its id moved (`list.rs`), and, in
//! the folder's pages, two that are each rows of a table or that a
//! blank line parts. (3) No name and no quoted string the head takes out
//! under the folder is in a line main added there since.
//! (4) `cargo check --all-targets` ends 0 on the merge's tree: run
//! here, in that tree's own shell (`past/check.rs`), where a run is
//! named, main moved a file of the head's since and the three
//! before it passed.
//!
//! Each is plain reading. A line main changed is one the merge's tree
//! holds that the merge of the head with the run's main doesn't, and
//! a line the head changed one that main doesn't hold; a change that
//! only takes lines out lies at the line before them and the next. A
//! name is what a line the head takes out of a file of Rust defines
//! (`past/words.rs`) and no line the head lays defines again, counted
//! as a whole word; a string is one a line the head takes out holds
//! and no line it lays does, counted as it is written. So a method
//! named as a hundred others are fails the term where main lays a
//! line with that word, and the run is made again as it was before.
//!
//! Two heads that each lay a row of one table of `RETRIES.md` lay
//! them a few lines apart, and a row of a table reads the same
//! whatever row lies near it. A sentence doesn't: the programs that
//! pin the pages' sentences read a page with each line's end as a
//! space, and a pin is a sentence of one paragraph, so two lines of
//! a page that no blank line parts are held as code's are. A blank
//! line parts two changes only where neither laid it: a head that
//! splits a paragraph where it rewords it moved the sentence main
//! reworded. And the crate is compiled alone, so a name it
//! loses that a line outside the folder holds is another thing of
//! that name.
//!
//! Where main moved the old-words list under a head that moves it,
//! the road asks the list's program on the merge with the main read,
//! whatever ran before, since it judges files the head may never
//! move. A run that stands past such a main is told with that run
//! still to make, so the two lines of one ask agree. So is a run
//! made before main last moved the list or the file, of a line of
//! the list and the file it counts that the head and main moved
//! between them (`counted.rs`). And where git was asked for the
//! merge and made it only with a conflict, no run is told as
//! standing: the road beside it says the head is remade.
//!
//! This reads no run: that the run named was green is its writer's
//! to say. The first three terms are signs, told and owing nothing.
//! The fourth is a fact: a merge's tree that doesn't compile is a red
//! at main the minute it lands, so one that ran and failed withholds
//! the yes until the head is remade on main, and one that couldn't
//! run withholds nothing and stays the writer's.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::ops::Range;
use std::path::Path;

use super::{JUDGED, Meeting, REMADE, files, listed, shown};
use crate::ready::plainly;
use crate::state::short;

pub mod check;
pub(super) mod lines;
mod words;

use check::{ASKED, Checked, Merge, Runs};

/// The word of an ask's environment that names the main a merge's
/// tree was run with.
pub const RAN_WITH: &str = "MERGED_RUN_MAIN";

/// How many lines from one of the head's a line of main's is near.
const NEAR: usize = 10;

/// What a head hears of the fourth term where it isn't run: no run
/// is named, or none stands by the terms before it.
const CHECK: &str = "(4) not run here: `cargo check --all-targets` in mycelium/ on that tree is \
     its writer's to run and to say with its end";

/// Why the fourth term isn't run for a head a gate before it
/// refused: it compiles for minutes, and the head is asked again.
const REFUSED: &str = "a gate before it refused the head in this ask, and it is run once none does";

/// Why the old-words list's program is still to run after a run
/// that stands.
const LISTED: &str = "main having moved the old-words list, which that program holds to files \
     the head may never move";

/// Where the terms are read from: the main a run was made with, or
/// the head's base, and what the head is told of which.
struct Since {
    /// The commit main's moves are read from.
    at: String,
    /// What the head is told of it.
    said: String,
}

/// Whether `older` is `newer` or under it in the repository at
/// `repo`, by git's own word.
pub(in crate::ready) fn under(repo: &Path, older: &str, newer: &str) -> Result<bool, String> {
    let asked = ["merge-base", "--is-ancestor", older, newer];
    let failed = |why: &str| format!("git {} failed: {why}", asked.join(" "));
    let ran = crate::gits::git()
        .arg("-C")
        .arg(repo)
        .args(asked)
        .output()
        .map_err(|error| failed(&error.to_string()))?;
    match ran.status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(failed(String::from_utf8_lossy(&ran.stderr).trim())),
    }
}

/// Where `commit`'s terms are read from, `named` being what
/// [`RAN_WITH`] holds: a main at or under the head's base is read as
/// that base, and one off main's line is no main a tree was run with.
/// Only a commit's whole id names one: a name that moves, as a
/// branch's does, reads as main itself, past which nothing moved.
/// And only a commit of main's own line since the base is one: a
/// pull's own commit, which main holds too, would leave that pull's
/// lines out of what main moved since.
fn since(met: &Meeting, commit: &str, named: Option<&str>) -> Result<Since, String> {
    let head = short(commit);
    let base = short(&met.base);
    let Some(named) = named else {
        return Ok(Since {
            at: met.base.clone(),
            said: format!(
                "{RAN_WITH} names no main a merge's tree was run with, so this is read \
                 since {base}, the base of {head}"
            ),
        });
    };
    if !matches!(named.len(), 40 | 64) || !named.bytes().all(|letter| letter.is_ascii_hexdigit()) {
        return Err(format!(
            "{RAN_WITH} names {named}, which isn't a commit's whole id: a name can move and \
             a short id can come to mean another commit, so the main a tree was run with is \
             named by its whole id"
        ));
    }
    let asked = format!("{named}^{{commit}}");
    let ran = crate::git_at(&met.repo, &["rev-parse", "--verify", &asked])?;
    if !under(&met.repo, &ran, &met.main)? {
        return Err(format!(
            "{RAN_WITH} names {}, which the main read, {}, doesn't hold",
            short(&ran),
            short(&met.main)
        ));
    }
    if under(&met.repo, &ran, &met.base)? {
        return Ok(Since {
            said: format!(
                "{RAN_WITH} names {}, which the base of {head} holds, so this is read since \
                 that base, {base}",
                short(&ran)
            ),
            at: met.base.clone(),
        });
    }
    let line = format!("{}..{}", met.base, met.main);
    let mains = crate::git_at(&met.repo, &["rev-list", "--first-parent", &line])?;
    if !mains.lines().any(|main| main == ran) {
        return Err(format!(
            "{RAN_WITH} names {}, which main holds off its own line from {base} to {}: a \
             pull's own commit is no main a tree was run with, so name the merge on main's \
             line that the tree was run with",
            short(&ran),
            short(&met.main)
        ));
    }
    Ok(Since {
        said: format!(
            "{RAN_WITH} names {} as the main a merge's tree was run with",
            short(&ran)
        ),
        at: ran,
    })
}

/// `count` of `thing`, said as a count of them.
fn counted(count: usize, thing: &str) -> String {
    if count == 1 {
        format!("1 {thing}")
    } else {
        format!("{count} {thing}s")
    }
}

/// The lines from `first` to `last`, as they are said.
fn span((first, last): (usize, usize)) -> String {
    if first == last {
        format!("line {first}")
    } else {
        format!("lines {first} to {last}")
    }
}

/// What is said of the old-words list, passed over by the second
/// term.
const LIST_ASIDE: &str = " the old-words list aside, which the first term holds,";

/// What two changes near each other in a page are, that the second
/// term passes over.
const PASSED_OVER: &str = "rows of a table, or lines a blank line parts from the head's";

/// What two changes near each other in a page aren't, that fail the
/// second term.
const READ_TOGETHER: &str = ", with no blank line between them and not each a row of a table";

/// What the second term found.
#[derive(Default)]
struct Near {
    /// Of each file that fails it, the nearest two changes that do.
    failed: Vec<String>,
    /// How many pairs near each other it passed over in pages.
    pairs: usize,
    /// How many pages hold such a pair.
    pages: usize,
    /// Of each such page, the nearest two it passed over.
    over: Vec<String>,
}

/// Two changes of one file, one the head's and one main's, and how
/// many lines lie between them.
type Pair<'a> = (usize, &'a lines::Change, &'a lines::Change);

/// The two of `pairs` with the fewest lines between them.
fn nearest(pairs: Vec<Pair<'_>>) -> Option<Pair<'_>> {
    pairs.into_iter().min_by_key(|(lies, ..)| *lies)
}

/// Whether each line `change` takes out or lays is a row of a table.
fn rows(change: &lines::Change) -> bool {
    (change.out.iter().chain(&change.laid)).all(|line| line.starts_with('|'))
}

/// The lines of the merged file that lie between two changes and
/// that neither laid: from the one after the last the earlier lays
/// to the one before the first the later does. A change that lays
/// none lies between the line it took lines out after and the next,
/// which both stood.
fn stood(one: &lines::Change, other: &lines::Change) -> Range<usize> {
    let (earlier, later) = if one.at <= other.at {
        (one, other)
    } else {
        (other, one)
    };
    let from = earlier.at + earlier.laid.len().max(1);
    let to = later.at + usize::from(later.laid.is_empty());
    from..to
}

/// Whether a blank line of `page`, the merged file's lines, parts
/// two changes: one that lies between them and that neither laid.
fn parted(page: &[&str], one: &lines::Change, other: &lines::Change) -> bool {
    stood(one, other).any(|line| {
        line.checked_sub(1)
            .and_then(|before| page.get(before))
            .is_some_and(|text| text.trim().is_empty())
    })
}

/// How many lines lie from one span to the other: none where they
/// share a line.
fn apart(one: (usize, usize), other: (usize, usize)) -> usize {
    if one.1 < other.0 {
        other.0 - one.1
    } else {
        one.0.saturating_sub(other.1)
    }
}

/// The first term: `tree`, which git merges the two as, where it
/// does with no conflict and each shared file's change stands over
/// it; what failed, where one doesn't.
fn same<'a>(met: &Meeting, tree: Option<&'a str>) -> Result<&'a str, String> {
    let Some(tree) = tree else {
        return Err("git merges the two only with a conflict".to_owned());
    };
    match met.shared.iter().find(|shared| !super::stands(shared)) {
        None => Ok(tree),
        Some(moved) => Err(format!(
            "{}'s change reads {} at the head and {} over the merge git makes as the tree {}",
            plainly(&moved.file),
            shown(moved.at_head.as_deref()),
            shown(moved.merged.as_deref()),
            short(tree)
        )),
    }
}

/// What the second term finds in `both`: of each where a line main
/// changed since the tree `ran` lies near one the head changed, in
/// the merge's `tree`, the nearest two. In a page, two that are each
/// rows of a table, or that a blank line neither laid parts, are
/// passed over, counted, and the nearest of them named: a row reads
/// the same whatever lies near it, and no sentence a program pins
/// wraps over a blank line.
fn near(met: &Meeting, tree: &str, ran: &str, both: &[&str]) -> Result<Near, String> {
    let mut found = Near::default();
    for &file in both {
        let changes = |from: &str| lines::between(&met.repo, from, tree, Some(file));
        let (heads, mains) = (changes(&met.main)?, changes(ran)?);
        let mut pairs: Vec<Pair> = heads
            .iter()
            .flat_map(|head| {
                mains
                    .iter()
                    .map(move |main| (apart(head.covers(), main.covers()), head, main))
            })
            .filter(|(lies, ..)| *lies <= NEAR)
            .collect();
        let page = super::page(file);
        let mut over: Vec<Pair> = Vec::new();
        if page && !pairs.is_empty() {
            let merged = crate::said_at(&met.repo, &["show", &format!("{tree}:{file}")])?;
            let merged: Vec<&str> = merged.lines().collect();
            (over, pairs) = pairs.into_iter().partition(|(_, head, main)| {
                (rows(head) && rows(main)) || parted(&merged, head, main)
            });
        }
        found.pairs += over.len();
        found.pages += usize::from(!over.is_empty());
        if let Some((_, head, main)) = nearest(over) {
            found.over.push(format!(
                "in {} main's {} and the head's {}",
                plainly(file),
                span(main.covers()),
                span(head.covers())
            ));
        }
        if let Some((lies, head, main)) = nearest(pairs) {
            found.failed.push(format!(
                "in {} main's {} and the head's {} lie {} apart{}",
                plainly(file),
                span(main.covers()),
                span(head.covers()),
                counted(lies, "line"),
                if page { READ_TOGETHER } else { "" }
            ));
        }
    }
    Ok(found)
}

/// The second term as it is told, and whether it passed, of `both`
/// over the merge's `tree` since the tree `ran`. The list's lines
/// each stand alone, and the first term held them by their own: no
/// nearness there fails a run.
fn second(met: &Meeting, tree: &str, ran: &str, both: &[&str]) -> Result<(bool, String), String> {
    let others: Vec<&str> = (both.iter().copied())
        .filter(|file| !super::list::is(file))
        .collect();
    let found = near(met, tree, ran, &others)?;
    if !found.failed.is_empty() {
        let failed = listed(found.failed.into_iter());
        return Ok((false, format!("(2) FAILED: {failed}")));
    }
    let aside = if others.len() < both.len() {
        LIST_ASIDE
    } else {
        ""
    };
    let over = if found.pairs == 0 {
        String::new()
    } else {
        format!(
            ", passing over {} in {} (the nearest {}): {PASSED_OVER}",
            counted(found.pairs, "pair"),
            counted(found.pages, "page"),
            listed(found.over.into_iter())
        )
    };
    Ok((
        true,
        format!(
            "(2) passed: in the {} both moved since,{aside} no line main changed lies \
             {NEAR} lines or fewer from one the head changed, in the merged file{over}",
            files(others.len())
        ),
    ))
}

/// What a head takes out: each name and each quoted string, with the
/// file it was first taken out of.
#[derive(Default)]
struct Taken {
    /// The names lines it takes out define and none it lays does.
    names: BTreeMap<String, String>,
    /// The strings lines it takes out hold and none it lays does.
    strings: BTreeMap<String, String>,
}

/// Whether git's name for a file is a file of Rust's.
fn rust(file: &str) -> bool {
    Path::new(file.trim_end_matches('"'))
        .extension()
        .is_some_and(|kind| kind == "rs")
}

/// What the changes `head` makes take out.
fn taken(head: &[lines::Change]) -> Taken {
    let laid = || head.iter().flat_map(|change| change.laid.iter());
    let again: BTreeSet<&str> = head
        .iter()
        .filter(|change| rust(&change.file))
        .flat_map(|change| change.laid.iter())
        .filter_map(|line| words::defined(line))
        .collect();
    let mut taken = Taken::default();
    for change in head {
        for line in &change.out {
            let name = words::defined(line).filter(|_| rust(&change.file));
            if let Some(name) = name.filter(|name| !again.contains(name)) {
                taken
                    .names
                    .entry(name.to_owned())
                    .or_insert_with(|| change.file.clone());
            }
            for string in words::strings(line) {
                if !laid().any(|line| line.contains(string)) {
                    taken
                        .strings
                        .entry(string.to_owned())
                        .or_insert_with(|| change.file.clone());
                }
            }
        }
    }
    taken
}

/// How many of the lines `mains` lay `holds`, and where the first
/// is: nothing where none does.
fn found(mains: &[lines::Change], holds: &dyn Fn(&str) -> bool) -> Option<String> {
    let mut held = mains.iter().flat_map(|change| {
        (change.laid.iter().enumerate())
            .filter(|(_, line)| holds(line))
            .map(|(within, _)| (&change.file, change.at + within))
    });
    let (file, line) = held.next()?;
    Some(format!(
        "is in {} main added, the first {} line {line}",
        counted(held.count() + 1, "line"),
        plainly(file)
    ))
}

/// The third term: how many names and strings `taken` holds and how
/// many lines `mains` lay, where none of them holds one; each that a
/// line holds, where one does.
fn unnamed(taken: &Taken, mains: &[lines::Change]) -> Result<String, Vec<String>> {
    let names = taken.names.iter().filter_map(|(name, file)| {
        found(mains, &|line| words::holds(line, name))
            .map(|held| format!("the name `{name}`, taken out of {}, {held}", plainly(file)))
    });
    let strings = taken.strings.iter().filter_map(|(string, file)| {
        found(mains, &|line| line.contains(string.as_str())).map(|held| {
            format!(
                "the string {}, taken out of {}, {held}",
                plainly(string),
                plainly(file)
            )
        })
    });
    let failed: Vec<String> = names.chain(strings).collect();
    if failed.is_empty() {
        Ok(format!(
            "none of the {} and {} the head takes out under {JUDGED} is in one of the {} \
             main added there since",
            counted(taken.names.len(), "name"),
            counted(taken.strings.len(), "quoted string"),
            counted(mains.iter().map(|change| change.laid.len()).sum(), "line")
        ))
    } else {
        Err(failed)
    }
}

/// How the line ends over the merge's `tree`: whether a run made
/// before `stands` by the second and third terms, whether the fourth
/// was `checked` here and passed, and why the old-words list's
/// program is `owed` on that tree all the same, where it is.
fn ends(stands: bool, checked: bool, owed: Option<&str>, tree: &str) -> String {
    let tree = short(tree);
    if !stands {
        return format!(
            "so no run made before stands: what the road names is run again, on the tree {tree}"
        );
    }
    let lands = owed.map_or_else(
        || "on it".to_owned(),
        |why| {
            format!(
                "once its writer has run `cargo test --test sources` on the tree {tree} of \
                 the merge with this main as well, {why}"
            )
        },
    );
    let fourth = if checked { "" } else { " where (4) ends 0" };
    format!(
        "so a green run of the library whole made on that merge's tree stands{fourth}, and \
         the head may land {lands}: the library's tests are laid whole on the landed merge \
         at once, their counts said with the landing, and a red there is its writer's \
         revert inside ten minutes"
    )
}

/// The line from its fourth term on, over the merge's `tree`:
/// `checked` is how the check ended where it was run, a run made
/// before `stands` by the terms above, and the list's program is
/// `owed` as [`ends`] says it. A check that ran and failed is what
/// the head owes.
fn closes(
    checked: Option<&Checked>,
    stands: bool,
    owed: Option<&str>,
    tree: &str,
) -> Result<String, String> {
    let fourth = match checked {
        None => CHECK.to_owned(),
        Some(Checked::Passed(seconds)) => format!(
            "(4) passed: {ASKED} ended 0 in {seconds} s in {JUDGED} on that tree, in the \
             tree's own shell"
        ),
        Some(Checked::Kept(on)) => format!(
            "(4) passed: as on the tree {}, whose {JUDGED}, flake and lock these are, where \
             {ASKED} ended 0, so it isn't run again",
            short(on)
        ),
        Some(Checked::Unrun(why)) => format!(
            "(4) could not be run here, since {}, so `cargo check --all-targets` in {JUDGED} \
             on that tree stays its writer's to run and to say with its end",
            plainly(why)
        ),
        Some(Checked::Failed { seconds, said }) => {
            return Err(format!(
                "(4) FAILED: {ASKED} ended 101, as a target that doesn't compile or a \
                 manifest cargo can't read does, after {seconds} s in {JUDGED} on the tree \
                 {}, in the tree's own shell: {}; a merge that doesn't compile is a red at \
                 main, so no yes is said of it, and {REMADE}",
                short(tree),
                plainly(said)
            ));
        }
    };
    let passed = matches!(checked, Some(Checked::Passed(_) | Checked::Kept(_)));
    Ok(format!("{fourth}; {}", ends(stands, passed, owed, tree)))
}

/// Why the old-words list's program is still to run on the merge
/// with the main read, whatever run stands, `touched` being what
/// main moved from `since` on: nothing where it isn't. Where the
/// road asks it whatever ran before, a run made with an earlier main
/// leaves it to run; so does one made before main last moved a
/// counted file or the list its line is in.
fn owed(met: &Meeting, since: &str, touched: &BTreeSet<String>) -> Option<String> {
    if met.shared.iter().any(|shared| shared.list) {
        return (since != met.main).then(|| LISTED.to_owned());
    }
    let halved = (met.counted.as_ref()).filter(|counted| counted.moved_in(touched));
    halved.map(|_| {
        format!(
            "a line of the old-words list and the file it counts having moved, one by the \
             head and one by main since {}, which that program alone holds to each other",
            short(since)
        )
    })
}

/// What a head none of whose files main moved since a run it names
/// is told after `opens`: that the run stands, with the program
/// `owed` on the merge's tree all the same, or that none does where
/// git was asked for the merge and made it only with a conflict.
fn unmoved(opens: &str, met: &Meeting, owed: Option<&str>) -> String {
    // Git is asked for the merge where main moved a file of the
    // head's since their base, or the two moved a counted file and
    // its line between them: no tree then is a conflict.
    let asked = !met.shared.is_empty() || met.counted.is_some();
    if asked && met.tree.is_none() {
        return format!(
            "{opens}; git merges the two only with a conflict, so no run made before \
             stands, and {REMADE}"
        );
    }
    let still = (met.tree.as_deref().zip(owed)).map_or_else(String::new, |(tree, why)| {
        format!(
            "; `cargo test --test sources` is still its writer's to run, on the tree {} of \
             the merge with this main, {why}",
            short(tree)
        )
    });
    format!("{opens}, so a run made on that merge's tree stands{still}")
}

/// What a head is told of a run, or what it owes where the merge's
/// tree doesn't compile.
type Said = Result<String, String>;

/// What `commit`, which moves `moves` under the folder, is told of a
/// run main has moved past, `named` being what [`RAN_WITH`] holds:
/// nothing where none is named and main moved no file of the head's.
/// The fourth term is asked of `runs` where a run is named and the
/// terms before it passed.
fn read(
    repo: &Path,
    (commit, main): (&str, &str),
    moves: &[&str],
    named: Option<&str>,
    runs: Runs,
) -> Result<Option<Said>, String> {
    let met = super::meet(repo, commit, main, moves)?;
    let head = short(commit);
    let since = since(&met, commit, named)?;
    let touched: BTreeSet<String> = crate::touched_in(&met.repo, &since.at, &met.main)?
        .into_iter()
        .collect();
    let both: Vec<&str> = (moves.iter().copied())
        .filter(|&file| touched.contains(file))
        .collect();
    let opens = format!(
        "mycelium's run past: {}; main has moved to {} and with it {} of the {} {head} moves \
         under {JUDGED}",
        since.said,
        short(&met.main),
        if both.is_empty() {
            "none".to_owned()
        } else {
            both.len().to_string()
        },
        files(moves.len())
    );
    let owed = owed(&met, &since.at, &touched);
    let owed = owed.as_deref();
    if both.is_empty() {
        return Ok(named.map(|_| Ok(unmoved(&opens, &met, owed))));
    }
    // Where git wasn't asked for the merge above, a file main moved
    // before the run and put back since being none it was asked for,
    // the merge is asked here: no tree there is no conflict.
    let made = match met.tree.clone() {
        None if met.shared.is_empty() => super::merge_of(&met.repo, &met.main, commit)?,
        made => made,
    };
    let tree = match same(&met, made.as_deref()) {
        Ok(tree) => tree,
        Err(failed) => {
            return Ok(Some(Ok(format!(
                "{opens}: (1) FAILED: {failed}; (2) and (3) are read only over a merge whose \
                 ids stand; so no run made before stands, and {REMADE}"
            ))));
        }
    };
    let ran = super::merge_of(&met.repo, &since.at, commit)?.ok_or_else(|| {
        format!(
            "git merges {head} with {} only with a conflict, so no tree of theirs was run",
            short(&since.at)
        )
    })?;
    let (near, second) = second(&met, tree, &ran, &both)?;
    // The crate is compiled alone: what a line outside the folder
    // names is no name of its own.
    let folder = Some(JUDGED.trim_end_matches('/'));
    let third = unnamed(
        &taken(&lines::between(&met.repo, &met.base, commit, folder)?),
        &lines::between(&met.repo, &since.at, &met.main, folder)?,
    );
    let stands = near && third.is_ok();
    let third = match third {
        Ok(passed) => format!("(3) passed: {passed}"),
        Err(failed) => format!("(3) FAILED: {}", listed(failed.into_iter())),
    };
    let terms = format!(
        "{opens}: (1) passed: git merges the two with no conflict as the tree {} and each \
         file's change reads the same over it as at the head; {second}; {third}",
        short(tree)
    );
    let merge = Merge {
        repo: &met.repo,
        main: &met.main,
        commit,
        tree,
    };
    let checked = (named.is_some() && stands).then(|| runs(&merge));
    Ok(Some(match closes(checked.as_ref(), stands, owed, tree) {
        Ok(closes) => Ok(format!("{terms}; {closes}")),
        Err(failed) => Err(format!("{terms}; {failed}")),
    }))
}

/// [`read`], of `commit`, whose change past `main` is `files`, in
/// the repository at `repo`, by what [`RAN_WITH`] holds in `named`,
/// this ask's environment: nothing where the head moves no file of
/// the folder. Where git couldn't be read the head is told that, and
/// whether a run stands is its writer's to read. What it owes is a
/// merge's tree that doesn't compile, by the check run here
/// (`check.rs`), which is run only where the gates before it let the
/// head by, as `stands` says.
pub fn here(
    repo: &Path,
    at: (&str, &str),
    files: &[String],
    named: &dyn Fn(&str) -> Option<OsString>,
    stands: bool,
) -> Result<Option<String>, String> {
    let refused = |_: &Merge| Checked::Unrun(REFUSED.to_owned());
    let runs: Runs = if stands { &check::ran } else { &refused };
    over(repo, at, files, named, runs)
}

/// [`here`], the fourth term asked of `runs`.
fn over(
    repo: &Path,
    (commit, main): (&str, &str),
    files: &[String],
    named: &dyn Fn(&str) -> Option<OsString>,
    runs: Runs,
) -> Result<Option<String>, String> {
    let moves: Vec<&str> = files
        .iter()
        .map(String::as_str)
        .filter(|file| file.starts_with(JUDGED))
        .collect();
    if moves.is_empty() {
        return Ok(None);
    }
    let named = named(RAN_WITH)
        .map(|ran| ran.to_string_lossy().trim().to_owned())
        .filter(|ran| !ran.is_empty());
    match read(repo, (commit, main), &moves, named.as_deref(), runs) {
        Ok(said) => said.transpose(),
        Err(why) => Ok(Some(format!(
            "mycelium's run past: whether a run made before main moved stands for {} wasn't \
             read here, so that is its writer's to read by mycelium/AGENTS.md: {}",
            short(commit),
            plainly(&why)
        ))),
    }
}

#[cfg(test)]
mod counted_tests;
#[cfg(test)]
mod fourth_tests;
#[cfg(test)]
mod list_tests;
#[cfg(test)]
mod pages_tests;
#[cfg(test)]
mod tests;
