//! Whether a run made on a merge's tree still stands once main has
//! moved past the main it was made with: told, term by term, and
//! refused only where clippy refuses the merge's tree.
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
//! merge as at the head, as the road reads it. (2) In each file of
//! code both moved since the run, no line main changed lies ten
//! lines or fewer from one the head changed, in the merged file: the
//! old-words list and the folder's pages aside (`past/near.rs`), the
//! list held by the first term and a page by what reads it, which is
//! run again. (3) No name the crate loses by the head and no quoted
//! string the head takes out under the folder is in a line main
//! added there since, a name being looked for in no page's line.
//! (4) Clippy, asked of every target as main's check asks it, ends
//! 0 on the merge's tree: run here, in that tree's own shell
//! (`past/check.rs`), where the ask says this machine lints a merged
//! tree ([`LINTS_HERE`]), main moved a file of the head's since and
//! the three before it passed ([`linted_here`]), a run named or not.
//!
//! Each is plain reading. A line main changed is one the merge's tree
//! holds that the merge of the head with the run's main doesn't, and
//! a line the head changed one that main doesn't hold; a change that
//! only takes lines out lies at the line before them and the next. A
//! name is what a line the head takes out of a file of Rust defines
//! (`past/words.rs`), where no line the head lays defines it again
//! and no line of Rust under the folder defines it still at the
//! head: of two things of one name the crate loses neither's name,
//! and the fourth term compiles, as it lints, what this one lets by.
//! It is counted
//! as a whole word, in the lines main added to files that are no
//! page: a method named as a word of prose is would fail on every
//! sentence that holds the word. A string is one a line the head
//! takes out holds and no line it lays does, counted as it is
//! written, in a page's line too, where a case may pin it.
//!
//! The crate is compiled alone, so a name it loses that a line
//! outside the folder holds is another thing of that name.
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
//! The fourth is a fact: a merge's tree clippy refuses, one that
//! doesn't compile among them, is a red at main the minute it lands,
//! so one that ran and failed withholds the yes until the head is
//! remade on main, and one that couldn't run withholds nothing and
//! stays the writer's.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::path::Path;

use super::{JUDGED, Meeting, REMADE, files, listed, shown};
use crate::ready::plainly;
use crate::state::short;

pub mod check;
pub(super) mod lines;
mod near;
mod words;

use check::{ASKED, BEING, Checked, Merge, Runs};

/// The word of an ask's environment that names the main a merge's
/// tree was run with.
pub const RAN_WITH: &str = "MERGED_RUN_MAIN";

/// The word of an ask's environment that says this machine lints a
/// merged tree, whatever it holds but nothing: `ready` can't tell a
/// machine lent for builds from one that isn't, and the lint is
/// minutes of every core. The run road lays a ready with it.
pub const LINTS_HERE: &str = "MERGED_TREE_LINTS_HERE";

/// Why the fourth term isn't run for an ask that doesn't hold
/// [`LINTS_HERE`], and what does.
const UNSAID: &str = "this ask didn't say this machine lints a merged tree, which a ready the \
     run road lays says and an ask on a machine lent for builds says with \
     MERGED_TREE_LINTS_HERE set";

/// Where the fourth term is its writer's to run, as a head hears it
/// where it isn't run here or couldn't be.
const WRITERS: &str = "in mycelium/ on that tree, in the crate's shell,";

/// Whether the fourth term is run here, for a head main moved a
/// file of: where the ask says this machine `lints` a merged tree
/// ([`LINTS_HERE`]) and a run `stands` by the terms before, one
/// named or the gate's own at the head. It lints for minutes, and a
/// head whose run doesn't stand runs the road's whole again on a
/// tree main will have moved past. The one place that says when: a
/// join of two heads that share no file is linted nowhere before it
/// lands, and widening this is what would lint it.
const fn linted_here(lints: bool, stands: bool) -> bool {
    lints && stands
}

/// Why the fourth term isn't run for a head a gate before it
/// refused: it lints for minutes, and the head is asked again.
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

/// What git says where it ends 0 of `asked` in the repository at
/// `repo`, and nothing where it ends 1, as it does of a question
/// whose answer is no.
fn answered(repo: &Path, asked: &[&str]) -> Result<Option<String>, String> {
    let failed = |why: &str| format!("git {} failed: {why}", asked.join(" "));
    let ran = crate::gits::git()
        .arg("-C")
        .arg(repo)
        .args(asked)
        .output()
        .map_err(|error| failed(&error.to_string()))?;
    match ran.status.code() {
        Some(0) => Ok(Some(String::from_utf8_lossy(&ran.stdout).into_owned())),
        Some(1) => Ok(None),
        _ => Err(failed(String::from_utf8_lossy(&ran.stderr).trim())),
    }
}

/// Whether `older` is `newer` or under it in the repository at
/// `repo`, by git's own word.
pub(in crate::ready) fn under(repo: &Path, older: &str, newer: &str) -> Result<bool, String> {
    let asked = ["merge-base", "--is-ancestor", older, newer];
    answered(repo, &asked).map(|said| said.is_some())
}

/// Whether a line of Rust under the folder defines `name` at
/// `commit`, in the repository at `repo`.
fn still(repo: &Path, commit: &str, name: &str) -> Result<bool, String> {
    let within = format!(":(glob){JUDGED}**/*.rs");
    let asked = ["grep", "-h", "-w", "-F", "-e", name, commit, "--", &within];
    let held = answered(repo, &asked)?.unwrap_or_default();
    Ok(held.lines().any(|line| words::defined(line) == Some(name)))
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

/// What the first term says besides where it passed files by their
/// own lines alone, main having laid lines beside their change:
/// nothing where it passed none so.
fn by_own(met: &Meeting) -> String {
    let own = met.shared.iter().filter(|shared| shared.own.is_some());
    match own.count() {
        0 => String::new(),
        1 => ", 1 file by its own lines alone, made with `--unified=0`".to_owned(),
        own => format!(", {own} files by their own lines alone, made with `--unified=0`"),
    }
}

/// What a head takes out: each name and each quoted string, with the
/// file it was first taken out of.
#[derive(Default)]
struct Taken {
    /// The names lines it takes out define, none it lays does and no
    /// Rust under the folder defines still.
    names: BTreeMap<String, String>,
    /// The names lines it takes out define and none it lays does,
    /// which Rust under the folder defines still: one of two things
    /// of a name, the other standing.
    still: BTreeSet<String>,
    /// The strings lines it takes out hold and none it lays does.
    strings: BTreeMap<String, String>,
}

/// Whether git's name for a file is a file of Rust's.
fn rust(file: &str) -> bool {
    Path::new(file.trim_end_matches('"'))
        .extension()
        .is_some_and(|kind| kind == "rs")
}

/// What the changes `head` makes take out, `still` saying whether
/// Rust under the folder defines a name at the head all the same.
fn taken(
    head: &[lines::Change],
    still: &dyn Fn(&str) -> Result<bool, String>,
) -> Result<Taken, String> {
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
            let unread = |name: &&str| {
                !again.contains(name)
                    && !taken.names.contains_key(*name)
                    && !taken.still.contains(*name)
            };
            if let Some(name) = name.filter(unread) {
                if still(name)? {
                    taken.still.insert(name.to_owned());
                } else {
                    taken.names.insert(name.to_owned(), change.file.clone());
                }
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
    Ok(taken)
}

/// How many of the lines `mains` lay `holds`, and where the first
/// is: nothing where none does.
fn found(mains: &[&lines::Change], holds: &dyn Fn(&str) -> bool) -> Option<String> {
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
/// line holds, where one does. A name is looked for in no line of a
/// page, and a string in each.
fn unnamed(taken: &Taken, mains: &[lines::Change]) -> Result<String, Vec<String>> {
    let all: Vec<&lines::Change> = mains.iter().collect();
    let code: Vec<&lines::Change> = (all.iter().copied())
        .filter(|change| !near::page(&change.file))
        .collect();
    let laid = |changes: &[&lines::Change]| -> usize {
        changes.iter().map(|change| change.laid.len()).sum()
    };
    let mains = &all;
    let names = taken.names.iter().filter_map(|(name, file)| {
        found(&code, &|line| words::holds(line, name))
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
    if !failed.is_empty() {
        return Err(failed);
    }
    let paged = match laid(&all) - laid(&code) {
        0 => String::new(),
        paged => format!(
            ", no name being looked for in the {} of a page among them",
            counted(paged, "line")
        ),
    };
    let still = match taken.still.len() {
        0 => String::new(),
        still => format!(
            ", {} aside that Rust under {JUDGED} defines still at the head",
            counted(still, "name")
        ),
    };
    Ok(format!(
        "none of the {} and {} the head takes out under {JUDGED} is in one of the {} main \
         added there since{paged}{still}",
        counted(taken.names.len(), "name"),
        counted(taken.strings.len(), "quoted string"),
        counted(laid(&all), "line")
    ))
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
/// `checked` is how the check ended where it was run, the ask says
/// this machine `lints` a merged tree or doesn't, a run made before
/// `stands` by the terms above, and the list's program is `owed` as
/// [`ends`] says it. A check that ran and failed is what the head
/// owes.
fn closes(
    checked: Option<&Checked>,
    (lints, stands): (bool, bool),
    owed: Option<&str>,
    tree: &str,
) -> Result<String, String> {
    let fourth = match checked {
        None if !lints => format!(
            "(4) not run here: {UNSAID}, so {ASKED} {WRITERS} is its writer's to run and to \
             say with its end"
        ),
        None => format!(
            "(4) not run here: {ASKED} {WRITERS} is its writer's to run and to say with its \
             end"
        ),
        Some(Checked::Passed(seconds)) => format!(
            "(4) passed: {ASKED}, {BEING}, ended 0 in {seconds} s in {JUDGED} on that tree, \
             in the tree's own shell"
        ),
        Some(Checked::Kept(on)) => format!(
            "(4) passed: as on the tree {}, whose {JUDGED}, flake and lock these are, where \
             {ASKED} ended 0, so it isn't run again",
            short(on)
        ),
        Some(Checked::Unrun(why)) => format!(
            "(4) could not be run here, since {}, so {ASKED} {WRITERS} stays its writer's \
             to run and to say with its end",
            plainly(why)
        ),
        Some(Checked::Failed { seconds, said }) => {
            return Err(format!(
                "(4) FAILED: {ASKED}, {BEING}, ended 101, as a line clippy refuses, a \
                 target that doesn't compile or a manifest cargo can't read does, after \
                 {seconds} s in {JUDGED} on the tree {}, in the tree's own shell: {}; a \
                 merge clippy refuses is a red at main, so no yes is said of it, and \
                 {REMADE}",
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

/// What a head is told of a run, or what it owes where clippy
/// refuses the merge's tree.
type Said = Result<String, String>;

/// What `commit`, which moves `moves` under the folder, is told of a
/// run main has moved past, `named` being what [`RAN_WITH`] holds:
/// nothing where none is named and main moved no file of the head's.
/// The fourth term is asked of `runs` where the ask says this
/// machine `lints` a merged tree and the terms before it passed.
fn read(
    repo: &Path,
    (commit, main): (&str, &str),
    moves: &[&str],
    (named, lints): (Option<&str>, bool),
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
    let (near, second) = near::second(&met, tree, &ran, &both)?;
    // The crate is compiled alone: what a line outside the folder
    // names is no name of its own.
    let folder = Some(JUDGED.trim_end_matches('/'));
    let still = |name: &str| still(&met.repo, commit, name);
    let third = unnamed(
        &taken(
            &lines::between(&met.repo, &met.base, commit, folder)?,
            &still,
        )?,
        &lines::between(&met.repo, &since.at, &met.main, folder)?,
    );
    let stands = near && third.is_ok();
    let third = match third {
        Ok(passed) => format!("(3) passed: {passed}"),
        Err(failed) => format!("(3) FAILED: {}", listed(failed.into_iter())),
    };
    let terms = format!(
        "{opens}: (1) passed: git merges the two with no conflict as the tree {} and each \
         file's change reads the same over it as at the head{}; {second}; {third}",
        short(tree),
        by_own(&met)
    );
    let merge = Merge {
        repo: &met.repo,
        main: &met.main,
        commit,
        tree,
    };
    let checked = linted_here(lints, stands).then(|| runs(&merge));
    let closed = closes(checked.as_ref(), (lints, stands), owed, tree);
    Ok(Some(match closed {
        Ok(closes) => Ok(format!("{terms}; {closes}")),
        Err(failed) => Err(format!("{terms}; {failed}")),
    }))
}

/// [`read`], of `commit`, whose change past `main` is `files`, in
/// the repository at `repo`, by what [`RAN_WITH`] and [`LINTS_HERE`]
/// hold in `named`, this ask's environment: nothing where the head
/// moves no file of the folder. Where git couldn't be read the head
/// is told that, and whether a run stands is its writer's to read.
/// What it owes is a merge's tree clippy refuses, by the check run
/// here (`check.rs`), which is run only where the gates before it
/// let the head by, as `stands` says.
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
    let held = |word: &str| {
        named(word)
            .map(|held| held.to_string_lossy().trim().to_owned())
            .filter(|held| !held.is_empty())
    };
    let ran = held(RAN_WITH);
    let asked = (ran.as_deref(), held(LINTS_HERE).is_some());
    match read(repo, (commit, main), &moves, asked, runs) {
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
