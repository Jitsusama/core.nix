//! A head main moved the harness under merges on main's rules too,
//! passed over the folder git makes of the two.
//!
//! The harness's gate runs a head's folder as it stands, so where
//! main has moved `harness/` since the head left it, what would land
//! is a folder no gate ran. A kept run told `MERGED=1`
//! (`harness/scripts/hgate-run.sh`) weighs that folder: where main
//! and the head moved no path of it both, every file in it is one a
//! gate judged, on one side or the other, and the run checks out what
//! git makes of the two and runs main's copy of the rules that read
//! the folder whole, `merged-rules.sh` among its scripts. At an end of
//! 0 it leaves `merged-HEAD8.log` in its `out`, three lines: `head
//! SHA main SHA merged TREE`, `rules ID` and `rc=0`, the tree being
//! the folder's in what git made and the id the one git gives the
//! copy of the rules that ran. A run that ran tests over that folder
//! says so in a line before the last, `tests N rc=0`, N being the
//! test files that ended 0 there, one or more.
//!
//! The file is read from the folder `HARNESS_MERGED_OUT` names, apart
//! from the pass's, since such a run empties its `out` as it starts.
//! It lets a head by where it names that head, a main whose
//! `harness/` is origin's main's still, the folder git makes here of
//! origin's main and the head, and the id git gives origin's main's
//! copy of the rules, and where origin's main has moved nothing its
//! gate judges by main's own copy since the main named (`stacked.rs`).
//! A run with a main that origin's main has moved `harness/` past
//! stands too, as `since` below says. That the two moved no path of the folder both,
//! and that every path of the folder git makes is as one of them left
//! it, is asked of git here as well, though the run refuses such a
//! pair: the file is all that is read of the run. A path git follows
//! across the folder's edge, moved by one and changed by the other, is
//! so found though neither moved it under the folder both. A path
//! main's own list gives to the rules alone (`by_rules.rs`) is left
//! out of both askings, and counted in what a head let by is told. So
//! is a path main's second list gives to the tests that reach it
//! (`by_tests.rs`), which the run runs over what git made once the
//! rules have passed there, leaving its file only where they passed
//! too. The file's count of them is asked wherever such a path is
//! among what both moved, and a file that counts tests where none is
//! lets no head by: a main's run that ran no test leaves three lines
//! whatever its list names, so the list alone weighs nothing.
//!
//! It stands beside the head's own pass and never in its place: that
//! is read from `HARNESS_GATE_OUT` as ever, over a base main holds.
//! The judges are asked from the run's main and not from that base:
//! the run ran main's rules as they stood at its main, so a rule main
//! moved between the two met the head there. A judge that is no rule,
//! a script of the gate's or a linter's config, moved between the two
//! never ran against the head, which the net after the merge is the
//! first to see. What neither weighs is the tests a change on one side
//! reaches through a file of the source the other moved, which the net
//! runs after the merge. A main that holds no such rules offers no such run, and
//! a head is then told what it was before there was one.
//!
//! Nothing signs the file. The head's own tests run beside the folder
//! it is written in, so it is the head's word as much as the run's,
//! as a gate's log is.

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use super::{JUDGED, by_rules, by_tests, folder_at, stacked};
use crate::state::short;

/// The word naming the `out` folder a merged run left.
pub const FOLDER: &str = "HARNESS_MERGED_OUT";

/// The rules a merged run runs, as the tree keeps them.
const RULES: &str = "harness/scripts/merged-rules.sh";

/// Why no merged run lets a head by.
#[derive(Debug, PartialEq, Eq)]
pub enum Unweighed {
    /// Main holds no rules to run over what git makes of two, so no
    /// such run is offered.
    Unoffered,
    /// No such run can speak for the head: why.
    Never(String),
    /// One could, and none read here does: why.
    Not(String),
}

impl Unweighed {
    /// What a head main moved the harness under is told after being
    /// told to be made again on main: nothing, where no such run is
    /// offered.
    pub fn said(&self) -> String {
        match self {
            Self::Unoffered => String::new(),
            Self::Never(why) => format!(
                "; no kept run told `MERGED=1` can weigh the two in that gate's place, since \
                 {why}"
            ),
            Self::Not(why) => format!(
                "; or, since the two moved no path of {JUDGED}/ both, lay a kept run told \
                 `MERGED=1` (`harness/scripts/hgate-run.sh`) in a folder of its own, and ask \
                 again with {FOLDER} naming its `out`, beside the pass's folder, wherever it \
                 was carried back: {why}"
            ),
        }
    }
}

/// What a merged run's file names: the head, the main it was merged
/// with, the folder git made of the two, and the rules that ran.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Weighed<'a> {
    head: &'a str,
    main: &'a str,
    made: &'a str,
    rules: &'a str,
    /// How many test files it says ended 0 over that folder, where it
    /// says so.
    tests: Option<usize>,
}

/// Whether `name` is an object's whole name, as git writes one.
fn whole(name: &str) -> bool {
    name.len() == 40 && name.bytes().all(|letter| letter.is_ascii_hexdigit())
}

/// How many test files `line`, the third of four in a merged run's
/// file, says ended 0: a count as a person writes one, of one or
/// more.
fn counted(line: &str) -> Option<usize> {
    let count = line.strip_prefix("tests ")?.strip_suffix(" rc=0")?;
    let plain = !count.starts_with('0') && count.bytes().all(|digit| digit.is_ascii_digit());
    count.parse().ok().filter(|_| plain)
}

/// What `text`, a merged run's file, names, where it reads as such a
/// run writes it at an end of 0: its three lines and no more, each
/// name an object's whole one, or four where the third counts the
/// test files that ended 0.
pub(super) fn read(text: &str) -> Option<Weighed<'_>> {
    let mut lines = text.lines();
    let (first, second, third) = (lines.next()?, lines.next()?, lines.next()?);
    let (tests, last) = match lines.next() {
        None => (None, third),
        Some(last) => (Some(counted(third)?), last),
    };
    let rules = second.strip_prefix("rules ")?;
    let words: Vec<&str> = first.split(' ').collect();
    let &["head", head, "main", main, "merged", made] = words.as_slice() else {
        return None;
    };
    let shaped = lines.next().is_none() && last == "rc=0";
    (shaped && [head, main, made, rules].into_iter().all(whole)).then_some(Weighed {
        head,
        main,
        made,
        rules,
        tests,
    })
}

/// Why a run's file that says `tests` test files ended 0 lets no head
/// by where both moved `theirs`, the paths main's list gives to the
/// tests that reach them: it counts none and a path is theirs, or it
/// counts some and none is. `file` is the file's name.
fn miscounted(file: &str, tests: Option<usize>, theirs: &HashSet<String>) -> Option<String> {
    let list = by_tests::LIST;
    match (tests, theirs.iter().min()) {
        (None, Some(such)) => Some(format!(
            "its {file} says of no test that it ended 0, and both moved {} path(s) main's \
             {list} gives to the tests that reach them, such as {}: lay the run again on a \
             main whose run leaves the line `tests N rc=0`",
            theirs.len(),
            super::super::plainly(such)
        )),
        (Some(count), None) => Some(format!(
            "its {file} says {count} test file(s) ended 0, and both moved no path main's \
             {list} gives to the tests that reach it, so no run of main's leaves that line: \
             lay the run again"
        )),
        (None, None) | (Some(_), Some(_)) => None,
    }
}

/// The id git gives `main`'s copy of the file at `path`, from the top
/// of the tree, in the repository at `repo`, or none where main holds
/// no such file: what git said where it didn't say.
pub(super) fn kept_at(repo: &Path, main: &str, path: &str) -> Result<Option<String>, String> {
    let listed = crate::said_at(repo, &["ls-tree", "--full-tree", main, "--", path])?;
    // A line of `ls-tree`: the mode, the kind and the id, then a tab
    // and the path.
    let mut named = listed.split(['\t', ' ']);
    Ok(match (named.next(), named.next(), named.next()) {
        (Some("100644" | "100755"), Some("blob"), Some(id)) => Some(id.to_owned()),
        _ => None,
    })
}

/// The paths that `from` and `to` hold otherwise, in the repository
/// at `repo`, a move read as a path gone and a path come, among those
/// the pathspecs `named` name.
fn moved_among(
    repo: &Path,
    from: &str,
    to: &str,
    named: &[String],
) -> Result<HashSet<String>, String> {
    let mut asked = vec!["diff", "--name-only", "--no-renames", "-z", from, to, "--"];
    asked.extend(named.iter().map(String::as_str));
    crate::gits::names(repo, &asked)
}

/// The paths of the harness's folder that `from` and `to` hold
/// otherwise, in the repository at `repo`, but those the pathspecs
/// `given` leave out. The folder is named from the top of the tree:
/// named plainly, git asked from a folder under the top would read
/// none of it and call any two the same.
fn moved(repo: &Path, from: &str, to: &str, given: &[String]) -> Result<HashSet<String>, String> {
    let mut named = vec![format!(":(top){JUDGED}")];
    named.extend_from_slice(given);
    moved_among(repo, from, to, &named)
}

/// The paths in both `one` and `other`, in order.
fn shared(one: &HashSet<String>, other: &HashSet<String>) -> Vec<String> {
    let mut both: Vec<String> = one.intersection(other).cloned().collect();
    both.sort_unstable();
    both
}

/// What main and a head both moved of the harness's folder since the
/// head left main.
struct Both {
    /// The paths no list of main's speaks for, in order.
    judged: Vec<String>,
    /// How many main's list gives to the rules alone.
    by_rules: usize,
    /// Those main's list gives to the tests that reach them, a path
    /// the rules' list names being none of them.
    by_tests: HashSet<String>,
}

/// The paths of the harness's folder that `main` and `commit` both
/// moved since `commit` left main, in the repository at `repo`: those
/// the pathspecs `rules` leave out counted, those the pathspecs
/// `tests` name beside them, and the rest.
fn both_moved(
    repo: &Path,
    commit: &str,
    main: &str,
    (rules, tests): (&[String], &[String]),
) -> Result<Both, String> {
    let left = crate::git_at(repo, &["merge-base", main, commit])?;
    let both = |given: &[String]| -> Result<Vec<String>, String> {
        Ok(shared(
            &moved(repo, &left, main, given)?,
            &moved(repo, &left, commit, given)?,
        ))
    };
    let beside_rules = both(rules)?;
    let by_rules = if rules.is_empty() {
        0
    } else {
        both(&[])?.len().saturating_sub(beside_rules.len())
    };
    // The rules' pathspecs come last, so what they leave out is left
    // out of what the tests' name too.
    let by_tests = if tests.is_empty() {
        HashSet::new()
    } else {
        let named = [tests, rules].concat();
        let heads = moved_among(repo, &left, commit, &named)?;
        let mut mains = moved_among(repo, &left, main, &named)?;
        mains.retain(|path| heads.contains(path));
        mains
    };
    let judged = beside_rules
        .into_iter()
        .filter(|path| !by_tests.contains(path))
        .collect();
    Ok(Both {
        judged,
        by_rules,
        by_tests,
    })
}

/// The paths of the harness's folder that `tree`, what git makes of
/// `main` and `commit`, holds as neither of them left it, in the
/// repository at `repo`, but those the pathspecs `given` leave out
/// and those of `by_tests`: a file no gate ran, on either side, and
/// no test of the merged run reaches.
fn as_neither(
    repo: &Path,
    tree: &str,
    (commit, main): (&str, &str),
    (given, by_tests): (&[String], &HashSet<String>),
) -> Result<Vec<String>, String> {
    let mut neither = shared(
        &moved(repo, main, tree, given)?,
        &moved(repo, commit, tree, given)?,
    );
    neither.retain(|path| !by_tests.contains(path));
    Ok(neither)
}

/// How a head let by is told of the paths both moved: `by_rules` of
/// them given to the rules alone and `by_tests` to the tests that
/// reach them.
fn moved_too(by_rules: usize, by_tests: usize) -> String {
    let rules = format!("each given to the rules alone by main's {}", by_rules::LIST);
    let tests = format!(
        "each given by main's {} to the tests that reach it",
        by_tests::LIST
    );
    match (by_rules, by_tests) {
        (0, 0) => "no path of it the head moved too".to_owned(),
        (rules_own, 0) => {
            format!("{rules_own} path(s) of it the head moved too, {rules}, and no other")
        }
        (0, tests_own) => {
            format!("{tests_own} path(s) of it the head moved too, {tests}, and no other")
        }
        (rules_own, tests_own) => format!(
            "{rules_own} path(s) of it the head moved too, {rules}, {tests_own} more, \
             {tests}, and no other"
        ),
    }
}

/// What git makes of `main` and `commit` in the repository at `repo`,
/// as git names that tree, and the harness's folder in it: none where
/// git makes no one tree of them, and what git said where it didn't
/// say.
fn made_of(repo: &Path, commit: &str, main: &str) -> Result<Option<(String, String)>, String> {
    let Some(tree) = super::super::which::merge_of(repo, main, commit)? else {
        return Ok(None);
    };
    let folder = crate::git_at(
        repo,
        &["rev-parse", "--verify", &format!("{tree}:{JUDGED}")],
    )?;
    Ok(Some((tree, folder)))
}

/// What a run merged with an older main still speaks for, once
/// origin's main has moved the harness's folder past that one.
struct Past {
    /// The folder git makes of the older main and the head.
    made: String,
    /// How many paths of the folder main has moved since.
    moved: usize,
    /// Those of them the head moved too, each given to the rules alone
    /// by main's list, in order.
    by_rules: Vec<String>,
}

/// What a run merged with `older`, a main that origin's `main` has
/// moved the harness's folder past, still speaks for in the repository
/// at `repo` ([`Past`]), `given` being the pathspecs that leave out
/// what main's list gives to the rules alone. What is wrong with the
/// run where it speaks for nothing that would land.
///
/// Until 16 December such a run let no head by, and every landing
/// under `harness/` sent each head waiting beside it back for another
/// run: twelve heads that day were passed by the keeper's hand on a
/// run made with an older main. The run stands where `older` is a
/// commit origin's main was at since the head left it, and main has
/// since moved no path of the folder that the head moved, but those
/// main's list gives to the rules alone (`by_rules.rs`). Each other
/// file that lands is then as the run weighed it or as a later
/// landing's own gate judged it. A path given to the tests that reach
/// it (`by_tests.rs`) is not left out: its tests ran over what git
/// made of the head and `older`, and a file a program loads is judged
/// by nothing else.
///
/// Until 18 December a path given to the rules alone let the run go
/// too, since the rules read the head's copy beside main's at `older`
/// and never beside the one main has now. That day a head was turned
/// back twice in eighteen minutes, the second time for a folder's note
/// main moved after the head's run of eleven minutes had passed, and
/// main moved the folder six times in those eleven: a head in a busy
/// folder lost that race without end.
///
/// What this gives up is a rule that reads the folder whole and fails
/// only on the head's files beside a later landing's, each passing
/// alone, and now also one that fails only on what git makes of the
/// head's copy and main's newer one of a path so given: two rows for
/// one file, an order, a count. No rules ran over that file, which a
/// head let by is told. The net after the merge is the first to see
/// either.
fn since(
    repo: &Path,
    (commit, main): (&str, &str),
    older: &str,
    given: &[String],
) -> Result<Past, String> {
    let unread = |why: String| format!("git didn't say what one would: {why}");
    let left = crate::git_at(repo, &["merge-base", main, commit]).map_err(unread)?;
    if !stacked::on_line(repo, older, (&left, main)).map_err(unread)? {
        return Err(format!(
            "the main it names, {}, is no commit origin's main was at since the head left it",
            short(older)
        ));
    }
    let mains = moved(repo, older, main, &[]).map_err(unread)?;
    let mut by_rules = shared(&mains, &moved(repo, &left, commit, &[]).map_err(unread)?);
    let both = shared(
        &moved(repo, older, main, given).map_err(unread)?,
        &moved(repo, &left, commit, given).map_err(unread)?,
    );
    by_rules.retain(|path| !both.contains(path));
    if let Some(such) = both.first() {
        return Err(format!(
            "it was merged with the main {}, and origin's main has since moved {} path(s) \
             of {JUDGED}/ that the head moved too, such as {}, which no rules read beside \
             the head's: lay the run again",
            short(older),
            both.len(),
            super::super::plainly(such)
        ));
    }
    let Some((_, made)) = made_of(repo, commit, older).map_err(unread)? else {
        return Err("git makes no one tree of the main it names and the head".to_owned());
    };
    Ok(Past {
        made,
        moved: mains.len(),
        by_rules,
    })
}

/// How a head let by on a run with an older main is told of what
/// main has moved since, as `past` says it.
fn moved_since(past: &Past) -> String {
    let moved = past.moved;
    if past.by_rules.is_empty() {
        return format!(
            ", since which origin's main has moved {moved} path(s) of {JUDGED}/, none of \
             them the head's nor what its gate judges by"
        );
    }
    let plain = |path: &String| super::super::plainly(path);
    let named: Vec<String> = past.by_rules.iter().map(plain).collect();
    format!(
        ", since which origin's main has moved {moved} path(s) of {JUDGED}/: {} the head \
         moved too, {}, each given to the rules alone by main's {}, whose rules ran before \
         main moved it again and not since; none of them is what its gate judges by",
        named.len(),
        named.join(", "),
        by_rules::LIST
    )
}

/// Whether `weighed`, what a merged run's file names, is of `commit`
/// and of what would land on `main` in the repository at `repo`, by
/// main's `rules` and the folder git `made` of the two: what the run
/// still speaks for past its own main, where main has moved the
/// folder since ([`since`], which `given` is handed to), and what is
/// wrong with the run where it isn't.
fn stands(
    repo: &Path,
    (commit, main): (&str, &str),
    (rules, made): (&str, &str),
    (weighed, given): (&Weighed, &[String]),
) -> Result<Option<Past>, String> {
    if weighed.head != commit {
        return Err(format!(
            "it names the head {}, not this one",
            short(weighed.head)
        ));
    }
    let mains = folder_at(repo, main)?;
    let weighs = folder_at(repo, weighed.main).map_err(|why| {
        format!(
            "the main it names, {}, wasn't read here: {why}",
            short(weighed.main)
        )
    })?;
    let past = if weighs == mains {
        None
    } else {
        Some(since(repo, (commit, main), weighed.main, given)?)
    };
    if weighed.rules != rules {
        return Err(format!(
            "it ran the rules git names {}, and origin's main's copy is {}",
            short(weighed.rules),
            short(rules)
        ));
    }
    let (made, of) = match &past {
        None => (made, "origin's main"),
        Some(past) => (past.made.as_str(), "the main it names"),
    };
    if weighed.made != made {
        return Err(format!(
            "it weighed the folder {}, and what git makes here of {of} and the head \
             holds {JUDGED}/ as {}",
            short(weighed.made),
            short(made)
        ));
    }
    stacked::judged_alike(repo, weighed.main, main).map_err(|why| {
        format!(
            "{why}; {} is the main it was merged with",
            short(weighed.main)
        )
    })?;
    Ok(past)
}

/// Whether a merged run lets `commit`, which `main` moved the harness
/// under, merge in the repository at `repo`, by the folder `named`:
/// what is told of one that does, and why none does.
pub fn lets(
    repo: &Path,
    commit: &str,
    main: &str,
    named: Option<&Path>,
) -> Result<String, Unweighed> {
    let unread = |why: String| Unweighed::Never(format!("git didn't say what one would: {why}"));
    let Some(rules) = kept_at(repo, main, RULES).map_err(unread)? else {
        return Err(named.map_or(Unweighed::Unoffered, |_| {
            Unweighed::Never(format!(
                "origin's main holds no {RULES} to run over what git makes of the two, so \
                 the folder {FOLDER} names is read by nothing"
            ))
        }));
    };
    let given = by_rules::given(repo, main).map_err(Unweighed::Never)?;
    let tests = by_tests::given(repo, main).map_err(Unweighed::Never)?;
    let both = both_moved(repo, commit, main, (&given, &tests)).map_err(unread)?;
    if let Some(such) = both.judged.first() {
        return Err(Unweighed::Never(format!(
            "both moved {} path(s) of {JUDGED}/ since the head left main, such as {}",
            both.judged.len(),
            super::super::plainly(such)
        )));
    }
    let Some((tree, made)) = made_of(repo, commit, main).map_err(unread)? else {
        return Err(Unweighed::Never(
            "git makes no one tree of origin's main and the head".to_owned(),
        ));
    };
    let neither =
        as_neither(repo, &tree, (commit, main), (&given, &both.by_tests)).map_err(unread)?;
    if let Some(such) = neither.first() {
        return Err(Unweighed::Never(format!(
            "what git makes of the two holds {} path(s) of {JUDGED}/ as neither origin's \
             main nor the head left them, such as {}",
            neither.len(),
            super::super::plainly(such)
        )));
    }
    let Some(folder) = named else {
        return Err(Unweighed::Not(format!("{FOLDER} names no folder here")));
    };
    let shown = super::super::plainly(&folder.display().to_string());
    let file = format!("merged-{}.log", commit.get(..8).unwrap_or(commit));
    let not = |why: String| {
        Unweighed::Not(format!(
            "the folder {FOLDER} names, {shown}, lets it by on no such run: {why}"
        ))
    };
    let text = fs::read_to_string(folder.join(&file))
        .map_err(|why| not(format!("its {file} wasn't read ({why})")))?;
    let weighed = read(&text).ok_or_else(|| {
        not(format!(
            "its {file} isn't the three lines a run that ended 0 leaves, `head SHA main SHA \
             merged TREE`, `rules ID` and `rc=0`, nor the four of one that ran tests, \
             `tests N rc=0` before the last"
        ))
    })?;
    let past = stands(repo, (commit, main), (&rules, &made), (&weighed, &given)).map_err(not)?;
    if let Some(why) = miscounted(&file, weighed.tests, &both.by_tests) {
        return Err(not(why));
    }
    let (over, after) = past.map_or_else(
        || ("the two".to_owned(), String::new()),
        |past| {
            (
                format!("main {} and the head", short(weighed.main)),
                moved_since(&past),
            )
        },
    );
    let too = moved_too(both.by_rules, both.by_tests.len());
    let (ran, through) = weighed.tests.map_or_else(
        || (String::new(), "a file"),
        |count| {
            (
                format!(" and that {count} test file(s) reaching a path so given ended 0 there,"),
                "a file of the source",
            )
        },
    );
    Ok(format!(
        "origin's main has moved {JUDGED}/ since the head left it, {too}, and main's rules \
         passed over the folder git makes of {over}, {} \
         ({shown}){after}; that main's copies ran, of the gate and of the rules,{ran} is its \
         writer's word, and the tests one side's change reaches through {through} the other \
         moved are the net's to run after the merge",
        short(weighed.made)
    ))
}

#[cfg(test)]
#[path = "merged_tests.rs"]
pub(super) mod tests;
